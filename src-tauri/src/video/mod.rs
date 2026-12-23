//! Turns frames into H.264 video. The encoder is specific to the operating system.

use bytes::Bytes;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use tokio::sync::{broadcast, watch};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::Encoder;

#[cfg(not(windows))]
mod unsupported;
#[cfg(not(windows))]
pub use self::unsupported::Encoder;

/// An encoded video frame (Annex B H.264).
#[derive(Clone)]
pub struct Packet {
    pub data: Bytes,
    /// Time elapsed since the previous frame.
    pub duration: Duration,
}

/// Where the encoder and the connected viewers meet. It stays the same when
/// capture stops and restarts.
#[derive(Clone)]
pub struct Hub {
    pub packets: broadcast::Sender<Packet>,
    /// Whether the stream is running.
    pub live: watch::Sender<bool>,
    keyframe: Arc<AtomicBool>,
    signal: Arc<(Mutex<bool>, Condvar)>,
}

impl Default for Hub {
    fn default() -> Self {
        Self {
            packets: broadcast::Sender::new(8),
            live: watch::Sender::new(false),
            keyframe: Arc::default(),
            signal: Arc::default(),
        }
    }
}

impl Hub {
    /// A newly connected viewer, or one that missed a frame, asks for a key frame.
    pub fn request_keyframe(&self) {
        self.keyframe.store(true, Ordering::Relaxed);
        self.wake();
    }

    /// Encoding starts with the first viewer and stops after the last one.
    pub fn subscribe(&self) -> broadcast::Receiver<Packet> {
        let packets = self.packets.subscribe();
        self.request_keyframe();
        packets
    }

    fn watched(&self) -> bool {
        self.packets.receiver_count() > 0
    }

    /// Wakes the encoder: a new frame, a new viewer or a request to stop.
    pub fn wake(&self) {
        let (flag, ready) = &*self.signal;
        *flag.lock().unwrap() = true;
        ready.notify_one();
    }

    pub fn frame_arrived(&self) {
        if self.watched() {
            self.wake();
        }
    }

    /// Waits until woken, but not longer than `limit`.
    fn wait(&self, limit: Duration) {
        let (flag, ready) = &*self.signal;
        let woken = flag.lock().unwrap();
        let (mut woken, _) = ready
            .wait_timeout_while(woken, limit, |woken| !*woken)
            .unwrap();
        *woken = false;
    }

    fn take_keyframe_request(&self) -> bool {
        self.keyframe.swap(false, Ordering::Relaxed)
    }
}
