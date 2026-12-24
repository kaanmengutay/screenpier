//! Recording and muting with the Windows audio interface (WASAPI).
//!
//! Sound is taken from programs, not from the speakers: that works while the speakers
//! are muted, and can be limited to one program.

use super::{CHANNELS, RATE};
use std::mem::ManuallyDrop;
use std::sync::mpsc;
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AUDIOCLIENT_ACTIVATION_PARAMS,
    AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS,
    ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Impl,
    IAudioCaptureClient, IAudioClient, IAudioRenderClient,
    PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
    WAVEFORMATEX,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetWindowThreadProcessId};
use windows::core::{BOOL, Error, HRESULT, Interface, Ref, Result, implement};

/// `WAVE_FORMAT_IEEE_FLOAT`
const FLOAT: u16 = 3;
const START_LIMIT: Duration = Duration::from_secs(3);
/// Wakes up at least this often, to see whether anyone still listens.
const WAIT_MS: u32 = 100;
/// Unit of the audio interface: 100 nanoseconds.
const BUFFER: i64 = 200 * 10_000;

pub struct Recorder {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    ready: HANDLE,
}

impl Recorder {
    pub fn start(source_id: &str) -> std::result::Result<Self, String> {
        Self::open(source_id).map_err(|error| error.to_string())
    }

    fn open(source_id: &str) -> Result<Self> {
        // This program's own sound is left out; it would come back as an echo.
        let (process, mode) = match window_process(source_id) {
            Some(process) => (process, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE),
            None => (
                std::process::id(),
                PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
            ),
        };
        let mut parameters = Box::new(AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            ..Default::default()
        });
        parameters.Anonymous.ProcessLoopbackParams = AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
            TargetProcessId: process,
            ProcessLoopbackMode: mode,
        };
        // Never dropped: that would free the parameters a second time.
        let mut wrapped = ManuallyDrop::new(PROPVARIANT::default());
        let format = format();
        // SAFETY: `parameters` and `format` outlive the calls that read them.
        unsafe {
            start_com();
            let inner = &mut wrapped.Anonymous.Anonymous;
            inner.vt = VT_BLOB;
            inner.Anonymous.blob = BLOB {
                cbSize: size_of_val(&*parameters) as u32,
                pBlobData: (&raw mut *parameters).cast(),
            };

            let (sender, activated) = mpsc::channel();
            let handler: IActivateAudioInterfaceCompletionHandler = Activated(sender).into();
            let operation = ActivateAudioInterfaceAsync(
                VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
                &IAudioClient::IID,
                Some(&raw const *wrapped),
                &handler,
            )?;
            if activated.recv_timeout(START_LIMIT).is_err() {
                // It may still read them later.
                Box::leak(parameters);
                return Err(Error::from_hresult(HRESULT(0x800705B4_u32 as i32)));
            }
            let (mut result, mut client) = (HRESULT(0), None);
            operation.GetActivateResult(&mut result, &mut client)?;
            result.ok()?;
            let client: IAudioClient = client.ok_or_else(Error::empty)?.cast()?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                BUFFER,
                0,
                &format,
                None,
            )?;
            let recorder = Self {
                capture: client.GetService()?,
                client,
                ready: CreateEventW(None, false, false, None)?,
            };
            recorder.client.SetEventHandle(recorder.ready)?;
            recorder.client.Start()?;
            Ok(recorder)
        }
    }

    /// Waits a moment for sound and adds it to `samples`.
    pub fn read(&mut self, samples: &mut Vec<f32>) -> std::result::Result<(), String> {
        self.read_waiting(samples)
            .map_err(|error| error.to_string())
    }

    fn read_waiting(&mut self, samples: &mut Vec<f32>) -> Result<()> {
        // SAFETY: the data is read between `GetBuffer` and `ReleaseBuffer`.
        unsafe {
            WaitForSingleObject(self.ready, WAIT_MS);
            while self.capture.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
                self.capture
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let count = frames as usize * CHANNELS;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    samples.resize(samples.len() + count, 0.0);
                } else {
                    samples.extend_from_slice(std::slice::from_raw_parts(data.cast(), count));
                }
                self.capture.ReleaseBuffer(frames)?;
            }
        }
        Ok(())
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        // SAFETY: the handle belongs to this recorder.
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.ready);
        }
    }
}

fn format() -> WAVEFORMATEX {
    let align = CHANNELS as u16 * 4;
    WAVEFORMATEX {
        wFormatTag: FLOAT,
        nChannels: CHANNELS as u16,
        nSamplesPerSec: RATE,
        nAvgBytesPerSec: RATE * u32::from(align),
        nBlockAlign: align,
        wBitsPerSample: 32,
        cbSize: 0,
    }
}

/// Plays sound on one output.
pub struct Player {
    client: IAudioClient,
    render: IAudioRenderClient,
    ready: HANDLE,
    size: u32,
}

impl Player {
    /// `id` as in `speakers`.
    pub fn open(id: &str) -> std::result::Result<Self, String> {
        Self::start(id).map_err(|error| error.to_string())
    }

    fn start(id: &str) -> Result<Self> {
        // SAFETY: `format` outlives the call that reads it.
        unsafe {
            let client: IAudioClient = speakers::activate(id)?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                0,
                0,
                &format(),
                None,
            )?;
            let player = Self {
                render: client.GetService()?,
                size: client.GetBufferSize()?,
                client,
                ready: CreateEventW(None, false, false, None)?,
            };
            player.client.SetEventHandle(player.ready)?;
            player.client.Start()?;
            Ok(player)
        }
    }

    /// Waits until there is room, and lets `fill` write that much.
    pub fn write(&mut self, mut fill: impl FnMut(&mut [f32])) -> std::result::Result<(), String> {
        // SAFETY: the memory is written between `GetBuffer` and `ReleaseBuffer`.
        let written: Result<()> = unsafe {
            WaitForSingleObject(self.ready, WAIT_MS);
            (|| {
                let room = self.size - self.client.GetCurrentPadding()?;
                if room > 0 {
                    let data = self.render.GetBuffer(room)?;
                    let count = room as usize * CHANNELS;
                    fill(std::slice::from_raw_parts_mut(data.cast(), count));
                    self.render.ReleaseBuffer(room, 0)?;
                }
                Ok(())
            })()
        };
        written.map_err(|error| error.to_string())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // SAFETY: the handle belongs to this player.
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.ready);
        }
    }
}

/// The end of a VB-CABLE that takes sound. Programs see its other end as the microphone
/// "CABLE Output".
pub fn virtual_cable() -> Option<String> {
    // For trying the microphone without the driver: the start of another output's name.
    #[cfg(debug_assertions)]
    if let Ok(other) = std::env::var("SCREENPIER_CABLE") {
        return speakers::named(|name| name.starts_with(&other));
    }
    speakers::named(|name| name.starts_with("CABLE Input"))
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Activated(mpsc::Sender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Activated_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

/// Every thread that uses the audio interface needs this once; repeating it is harmless.
fn start_com() {
    // SAFETY: no requirements.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

/// The program that a `window:…` source belongs to.
fn window_process(source_id: &str) -> Option<u32> {
    let handle: isize = source_id.strip_prefix("window:")?.parse().ok()?;
    let window = HWND(handle as *mut _);
    let frame = process_of(window);
    // The window of a Store app belongs to a Windows program; the app itself is inside.
    let mut search = (frame, frame);
    // SAFETY: `search` outlives the call.
    unsafe {
        let _ = EnumChildWindows(
            Some(window),
            Some(find_other_process),
            LPARAM(&raw mut search as isize),
        );
    }
    let is_frame = program_name(frame).is_some_and(|name| name == "applicationframehost.exe");
    Some(if is_frame { search.1 } else { frame })
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    // SAFETY: an old handle only gives 0.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process
}

unsafe extern "system" fn find_other_process(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: points to the pair in `window_process`.
    let (frame, found) = unsafe { &mut *(search.0 as *mut (u32, u32)) };
    let process = process_of(window);
    if process != 0 && process != *frame {
        *found = process;
        return false.into();
    }
    true.into()
}

/// File name of a running program, in lower case.
fn program_name(process: u32) -> Option<String> {
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows::core::PWSTR;
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    // SAFETY: the buffer and its length belong together, and the handle is closed.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let read = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(handle);
        read.ok()?;
    }
    let path = String::from_utf16_lossy(&path[..length as usize]).to_lowercase();
    path.rsplit('\\').next().map(str::to_owned)
}

/// The mute switch of the speakers, as in the Windows volume control.
pub mod speakers {
    use super::start_com;
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        DEVICE_STATE_ACTIVE, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCommunications,
        eConsole, eRender,
    };
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
    use windows::core::{HSTRING, Interface, Result};

    fn devices() -> Result<IMMDeviceEnumerator> {
        start_com();
        // SAFETY: COM was started on this thread.
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
    }

    /// Speakers that programs use now; calls can have their own.
    pub fn in_use() -> Vec<String> {
        let Ok(devices) = devices() else {
            return Vec::new();
        };
        let mut found: Vec<String> = [eConsole, eCommunications]
            .into_iter()
            // SAFETY: plain calls.
            .filter_map(|role| unsafe { devices.GetDefaultAudioEndpoint(eRender, role) }.ok())
            .filter_map(|device| id_of(&device).ok())
            .collect();
        found.dedup();
        found
    }

    fn id_of(device: &IMMDevice) -> Result<String> {
        // SAFETY: the text is copied before it is freed.
        unsafe {
            let id = device.GetId()?;
            let text = id.to_string().unwrap_or_default();
            CoTaskMemFree(Some(id.0.cast()));
            Ok(text)
        }
    }

    /// The first active output whose name fits.
    pub fn named(fits: impl Fn(&str) -> bool) -> Option<String> {
        // SAFETY: plain calls.
        unsafe {
            let all = devices()
                .ok()?
                .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
                .ok()?;
            (0..all.GetCount().ok()?)
                .filter_map(|index| all.Item(index).ok())
                .find(|device| {
                    let name = device
                        .OpenPropertyStore(STGM_READ)
                        .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName));
                    name.is_ok_and(|name| fits(&name.to_string()))
                })
                .and_then(|device| id_of(&device).ok())
        }
    }

    fn volume(id: &str) -> Result<IAudioEndpointVolume> {
        activate(id)
    }

    /// Opens one of the interfaces of an output.
    pub fn activate<T: Interface>(id: &str) -> Result<T> {
        // SAFETY: plain calls.
        unsafe {
            devices()?
                .GetDevice(&HSTRING::from(id))?
                .Activate(CLSCTX_ALL, None)
        }
    }

    pub fn is_muted(id: &str) -> bool {
        // SAFETY: plain call.
        volume(id).is_ok_and(|volume| unsafe { volume.GetMute() }.is_ok_and(|on| on.as_bool()))
    }

    pub fn mute(id: &str) {
        switch(id, true);
    }

    pub fn unmute(id: &str) {
        switch(id, false);
    }

    fn switch(id: &str, muted: bool) {
        // SAFETY: plain call.
        let done = volume(id).and_then(|volume| unsafe { volume.SetMute(muted, std::ptr::null()) });
        if let Err(error) = done {
            eprintln!("speakers could not be changed: {error}");
        }
    }
}
