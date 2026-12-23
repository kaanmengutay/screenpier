//! Hardware H.264 encoding on the GPU through Media Foundation.

use super::{Hub, Packet};
use crate::capture::{Frames, Image, fps};
use bytes::Bytes;
use std::mem::ManuallyDrop;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{GUID, Interface, Result};

/// Finest quality the encoder may use (H.264 QP; lower is finer). Without this
/// limit simple pictures use the whole bitrate for detail the eye cannot see.
const FINEST_QP: u32 = 20;

/// The bitrate goes up at 60 fps so the picture stays just as sharp.
fn bitrate() -> u32 {
    if fps() == 60 { 12_000_000 } else { 8_000_000 }
}
const MAX_WIDTH: u32 = 1920;
/// The last frame is resent at this interval even if the screen does not change.
const REPEAT_AFTER: Duration = Duration::from_millis(500);
/// With no viewer there is nothing to do; new viewers wake the encoder.
const IDLE: Duration = Duration::from_secs(60);

pub struct Encoder {
    hub: Hub,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Encoder {
    /// Pulls frames from `frames` for as long as someone is watching.
    pub fn new(hub: Hub, frames: Arc<Frames>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let worker = Worker {
            hub: hub.clone(),
            frames,
            stop: stop.clone(),
        };
        let thread = std::thread::spawn(move || {
            if let Err(error) = worker.run() {
                eprintln!("video encoder stopped: {error}");
                // So the viewer does not stay stuck on an old frame.
                worker.hub.live.send_replace(false);
            }
        });
        Self {
            hub,
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.hub.wake();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Worker {
    hub: Hub,
    frames: Arc<Frames>,
    stop: Arc<AtomicBool>,
}

impl Worker {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn run(&self) -> Result<()> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        let started = Instant::now();
        while !self.stopped() {
            if !self.hub.watched() || self.frames.sequence() == 0 {
                self.hub.wait(IDLE);
                continue;
            }
            unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL)? };
            let done = self.watch(started);
            self.frames.release_nv12();
            unsafe { MFShutdown()? };
            done?;
        }
        Ok(())
    }

    /// Runs while there are viewers. The encoder is rebuilt if the window is resized.
    fn watch(&self, started: Instant) -> Result<()> {
        let mut nv12 = Vec::new();
        while !self.stopped() && self.hub.watched() {
            let image = self.frames.nv12(MAX_WIDTH, &mut nv12);
            match image {
                // Hardware encoders reject very small frames.
                Some(image) if image.width >= 160 && image.height >= 64 => {
                    self.encode(image, &mut nv12, started)?;
                }
                _ => self.hub.wait(REPEAT_AFTER),
            }
        }
        Ok(())
    }

    /// Encodes until stopped, until nobody watches or until the frame size changes.
    fn encode(&self, first: Image, nv12: &mut Vec<u8>, started: Instant) -> Result<()> {
        let (hub, size) = (&self.hub, (first.width, first.height));
        let (transform, codec) = create_transform(size.0, size.1)?;
        let events: IMFMediaEventGenerator = transform.cast()?;
        unsafe {
            transform.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            transform.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
        }

        let mut last_input = Instant::now();
        let mut last_output = Instant::now();
        let mut wanted_inputs = 0u32;
        let mut in_flight = 0u32;
        let mut keyframe = false;
        // `nv12` holds this frame. It is resent if the screen does not change.
        let mut sequence = first.sequence;
        let mut fresh = true;
        // Windows can deliver more frames than asked for, for example 72 per
        // second on a 144 Hz screen.
        let interval = Duration::from_secs(1) / fps();
        let mut due = Instant::now();

        loop {
            // The encoder is driven by "need input" and "have output" events.
            loop {
                let event = match unsafe { events.GetEvent(MF_EVENT_FLAG_NO_WAIT) } {
                    Ok(event) => event,
                    Err(error) if error.code() == MF_E_NO_EVENTS_AVAILABLE => break,
                    Err(error) => return Err(error),
                };
                let kind = unsafe { event.GetType()? } as i32;
                if kind == METransformNeedInput.0 {
                    wanted_inputs += 1;
                } else if kind == METransformHaveOutput.0
                    && let Some(data) = read_output(&transform)?
                {
                    in_flight = in_flight.saturating_sub(1);
                    let duration = last_output.elapsed();
                    last_output = Instant::now();
                    // Sending fails when there is no viewer; that is fine.
                    let _ = hub.packets.send(Packet {
                        data: Bytes::from(data),
                        duration,
                    });
                }
            }

            if self.stopped() || !hub.watched() {
                break;
            }
            keyframe |= hub.take_keyframe_request();
            let now = Instant::now();
            let waiting = self.frames.sequence() != sequence;
            let changed = fresh || (waiting && (keyframe || now >= due));
            let repeat = keyframe || last_input.elapsed() >= REPEAT_AFTER;
            if wanted_inputs == 0 || !(changed || repeat) {
                // Encoder events do not wake this thread, so look again soon if
                // one is expected. Otherwise sleep until something happens.
                hub.wait(if wanted_inputs == 0 || in_flight > 0 {
                    Duration::from_millis(2)
                } else if waiting {
                    due - now
                } else {
                    REPEAT_AFTER.saturating_sub(last_input.elapsed())
                });
                continue;
            }
            if changed && !fresh {
                match self.frames.nv12(MAX_WIDTH, nv12) {
                    Some(image) if (image.width, image.height) == size => {
                        sequence = image.sequence;
                    }
                    _ => break,
                }
            }
            fresh = false;
            if changed {
                due = due.max(now - interval) + interval;
            }

            if keyframe {
                unsafe { codec.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &VARIANT::from(1u32))? };
                keyframe = false;
            }
            let sample = create_sample(nv12, started.elapsed())?;
            unsafe { transform.ProcessInput(0, &sample, 0)? };
            wanted_inputs -= 1;
            in_flight += 1;
            last_input = Instant::now();
        }

        unsafe {
            transform.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0)?;
            // Release the encoding session on the GPU right away.
            if let Ok(shutdown) = transform.cast::<IMFShutdown>() {
                shutdown.Shutdown()?;
            }
        }
        Ok(())
    }
}

/// Prepares the first hardware encoder that accepts the settings.
fn create_transform(width: u32, height: u32) -> Result<(IMFTransform, ICodecAPI)> {
    let input = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_NV12,
    };
    let output = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count = 0;
    unsafe {
        MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER,
            Some(&input),
            Some(&output),
            &mut list,
            &mut count,
        )?;
    }
    let mut failure = windows::core::Error::new(
        MF_E_TOPO_CODEC_NOT_FOUND,
        crate::i18n::tr(
            "donanım H.264 kodlayıcı bulunamadı",
            "no hardware H.264 encoder found",
        ),
    );
    let mut found = None;
    for index in 0..count as usize {
        // `take`: takes ownership of each input and releases the COM reference.
        let Some(activate) = (unsafe { (*list.add(index)).take() }) else {
            continue;
        };
        if found.is_none() {
            match configure(&activate, width, height) {
                Ok(pair) => found = Some(pair),
                Err(error) => failure = error,
            }
        }
    }
    unsafe { CoTaskMemFree(Some(list as *const _)) };
    found.ok_or(failure)
}

fn configure(activate: &IMFActivate, width: u32, height: u32) -> Result<(IMFTransform, ICodecAPI)> {
    unsafe {
        let transform: IMFTransform = activate.ActivateObject()?;
        transform
            .GetAttributes()?
            .SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1)?;

        let codec: ICodecAPI = transform.cast()?;
        // Set before the output type: NVIDIA's encoder reports success afterwards
        // too, but then keeps its own keyframe interval.
        // Not every encoder supports every setting; unsupported ones are skipped.
        let settings: [(GUID, VARIANT); 6] = [
            (CODECAPI_AVLowLatencyMode, VARIANT::from(true)),
            (
                CODECAPI_AVEncCommonRateControlMode,
                VARIANT::from(eAVEncCommonRateControlMode_CBR.0 as u32),
            ),
            (CODECAPI_AVEncCommonMeanBitRate, VARIANT::from(bitrate())),
            (CODECAPI_AVEncVideoMinQP, VARIANT::from(FINEST_QP)),
            (CODECAPI_AVEncMPVGOPSize, VARIANT::from(fps() * 4)),
            (CODECAPI_AVEncMPVDefaultBPictureCount, VARIANT::from(0u32)),
        ];
        for (key, value) in &settings {
            let _ = codec.SetValue(key, value);
        }

        // On encoders the output type is set before the input type.
        let output = video_type(MFVideoFormat_H264, width, height)?;
        output.SetUINT32(&MF_MT_AVG_BITRATE, bitrate())?;
        output.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Base.0 as u32)?;
        transform.SetOutputType(0, &output, 0)?;
        transform.SetInputType(0, &video_type(MFVideoFormat_NV12, width, height)?, 0)?;

        Ok((transform, codec))
    }
}

fn video_type(subtype: GUID, width: u32, height: u32) -> Result<IMFMediaType> {
    let pair = |high: u32, low: u32| (u64::from(high) << 32) | u64::from(low);
    unsafe {
        let kind = MFCreateMediaType()?;
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        kind.SetGUID(&MF_MT_SUBTYPE, &subtype)?;
        kind.SetUINT64(&MF_MT_FRAME_SIZE, pair(width, height))?;
        kind.SetUINT64(&MF_MT_FRAME_RATE, pair(fps(), 1))?;
        kind.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        Ok(kind)
    }
}

/// Media Foundation expresses durations in units of 100 nanoseconds.
fn create_sample(nv12: &[u8], time: Duration) -> Result<IMFSample> {
    unsafe {
        let buffer = MFCreateMemoryBuffer(nv12.len() as u32)?;
        let mut data = std::ptr::null_mut();
        buffer.Lock(&mut data, None, None)?;
        std::ptr::copy_nonoverlapping(nv12.as_ptr(), data, nv12.len());
        buffer.Unlock()?;
        buffer.SetCurrentLength(nv12.len() as u32)?;

        let sample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;
        sample.SetSampleTime((time.as_nanos() / 100) as i64)?;
        sample.SetSampleDuration(10_000_000 / i64::from(fps()))?;
        Ok(sample)
    }
}

fn read_output(transform: &IMFTransform) -> Result<Option<Vec<u8>>> {
    unsafe {
        let info = transform.GetOutputStreamInfo(0)?;
        let provides = info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 != 0;
        let own_sample = if provides {
            None
        } else {
            let sample = MFCreateSample()?;
            sample.AddBuffer(&MFCreateMemoryBuffer(info.cbSize)?)?;
            Some(sample)
        };
        let mut output = [MFT_OUTPUT_DATA_BUFFER {
            pSample: ManuallyDrop::new(own_sample),
            ..Default::default()
        }];
        let mut status = 0;
        let result = transform.ProcessOutput(0, &mut output, &mut status);
        let sample = ManuallyDrop::take(&mut output[0].pSample);
        drop(ManuallyDrop::take(&mut output[0].pEvents));

        match result {
            Ok(()) => {}
            Err(error) if error.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                transform.SetOutputType(0, &transform.GetOutputAvailableType(0, 0)?, 0)?;
                return Ok(None);
            }
            Err(error) => return Err(error),
        }
        let Some(sample) = sample else {
            return Ok(None);
        };

        let buffer = sample.ConvertToContiguousBuffer()?;
        let mut data = std::ptr::null_mut();
        let mut length = 0;
        buffer.Lock(&mut data, None, Some(&mut length))?;
        let mut bytes = std::slice::from_raw_parts(data, length as usize).to_vec();
        buffer.Unlock()?;

        // Add the SPS/PPS header to a key frame if missing; the browser cannot decode without it.
        if has_nal(&bytes, 5) && !has_nal(&bytes, 7) {
            let mut header = sequence_header(transform)?;
            header.append(&mut bytes);
            bytes = header;
        }
        Ok(Some(bytes))
    }
}

/// Whether the Annex B stream contains a NAL unit of the given type.
pub(crate) fn has_nal(data: &[u8], kind: u8) -> bool {
    data.windows(4)
        .any(|w| w[..3] == [0, 0, 1] && w[3] & 0x1F == kind)
}

fn sequence_header(transform: &IMFTransform) -> Result<Vec<u8>> {
    unsafe {
        let kind = transform.GetOutputCurrentType(0)?;
        let size = kind.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER)?;
        let mut header = vec![0; size as usize];
        kind.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut header, None)?;
        Ok(header)
    }
}
