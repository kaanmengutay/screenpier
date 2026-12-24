//! Sends the sound of a session to its devices, and plays the microphone of a device (`voice`).
//! Recording and playing are specific to the operating system.
//!
//! Nothing is recorded until sending sound is chosen on the computer *and* a device
//! listens; both can change at any time.

mod opus;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use self::windows::{Player, Recorder, speakers, virtual_cable};

#[cfg(not(windows))]
mod unsupported;
#[cfg(not(windows))]
use self::unsupported::{Player, Recorder, speakers, virtual_cable};

mod voice;
pub use voice::Voice;

mod silence;
pub use silence::{restore_speakers, setup as setup_silence};

use bytes::Bytes;
use serde::{Deserialize, Serialize};
use silence::Silence;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{broadcast, watch};

/// Samples per second. Everything is stereo.
pub const RATE: u32 = 48_000;
pub const CHANNELS: usize = 2;
/// Length of one packet.
pub const PACKET: Duration = Duration::from_millis(20);
/// Samples in one packet, of both channels.
const PACKET_SAMPLES: usize = RATE as usize / 50 * CHANNELS;

/// Whether a device can be the microphone: the driver that makes it look like one is there.
pub fn microphone_ready() -> bool {
    virtual_cable().is_some()
}

/// Where the sound comes out.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Output {
    /// Nothing is sent.
    Computer,
    Both,
    /// The computer is silent while a device listens.
    Devices,
}

/// The sound of one session.
#[derive(Clone)]
pub struct Sound(Arc<Shared>);

struct Shared {
    /// `monitor:…` gives everything the computer plays, `window:…` only that program.
    source_id: String,
    packets: broadcast::Sender<Bytes>,
    output: watch::Sender<Output>,
    recording: Mutex<bool>,
}

impl Sound {
    pub fn of(source_id: &str) -> Self {
        Self(Arc::new(Shared {
            source_id: source_id.to_owned(),
            packets: broadcast::Sender::new(16),
            output: watch::Sender::new(Output::Computer),
            recording: Mutex::default(),
        }))
    }

    pub fn output(&self) -> Output {
        *self.0.output.borrow()
    }

    pub fn set_output(&self, output: Output) {
        self.0.output.send_replace(output);
        self.record_if_wanted();
    }

    /// Tells when the choice changes.
    pub fn watch_output(&self) -> watch::Receiver<Output> {
        self.0.output.subscribe()
    }

    /// Opus packets, for as long as the result is kept.
    pub fn listen(&self) -> broadcast::Receiver<Bytes> {
        let packets = self.0.packets.subscribe();
        self.record_if_wanted();
        packets
    }

    fn wanted(&self) -> bool {
        self.output() != Output::Computer && self.0.packets.receiver_count() > 0
    }

    fn record_if_wanted(&self) {
        let mut recording = self.0.recording.lock().unwrap();
        if *recording || !self.wanted() {
            return;
        }
        *recording = true;
        let sound = self.clone();
        std::thread::spawn(move || {
            loop {
                if let Err(error) = sound.record() {
                    eprintln!("sound could not be recorded: {error}");
                    sound.0.output.send_replace(Output::Computer);
                }
                // Checked under the lock, or a device that starts to listen now would be missed.
                let mut recording = sound.0.recording.lock().unwrap();
                if !sound.wanted() {
                    *recording = false;
                    break;
                }
            }
        });
    }

    /// Records and sends until nobody wants it any more.
    fn record(&self) -> Result<(), String> {
        let mut recorder = Recorder::start(&self.0.source_id)?;
        let mut encoder = opus::Encoder::new()?;
        let mut samples = Vec::with_capacity(PACKET_SAMPLES * 4);
        let mut silence: Option<Silence> = None;
        while self.wanted() {
            if self.output() == Output::Devices {
                silence.get_or_insert_with(Silence::new).keep();
            } else {
                silence = None;
            }
            recorder.read(&mut samples)?;
            let (packets, rest) = samples.as_chunks::<PACKET_SAMPLES>();
            let sent = samples.len() - rest.len();
            for packet in packets {
                let _ = self.0.packets.send(encoder.encode(packet)?);
            }
            samples.drain(..sent);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_recorded_without_a_choice_and_a_listener() {
        let sound = Sound::of("monitor:1");
        assert_eq!(sound.output(), Output::Computer);
        let listener = sound.listen();
        assert!(!sound.wanted());
        assert!(!*sound.0.recording.lock().unwrap());
        drop(listener);
        sound.set_output(Output::Both);
        assert!(!sound.wanted());
        assert!(!*sound.0.recording.lock().unwrap());
    }

    // Needs a sound device: cargo test -- --ignored --nocapture
    #[test]
    #[ignore]
    fn recording_gives_fifty_packets_a_second() {
        let sound = Sound::of("monitor:1");
        sound.set_output(Output::Both);
        let mut listener = sound.listen();
        std::thread::sleep(Duration::from_millis(500));
        while !matches!(
            listener.try_recv(),
            Err(broadcast::error::TryRecvError::Empty)
        ) {}
        let mut packets = 0;
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(100));
            while listener.try_recv().is_ok() {
                packets += 1;
            }
        }
        println!("{packets} packets in 2 seconds");
        assert!((90..=110).contains(&packets));
        drop(listener);
        std::thread::sleep(Duration::from_millis(500));
        assert!(!*sound.0.recording.lock().unwrap());
    }
}
