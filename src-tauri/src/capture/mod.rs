//! Screen capture. Each operating system has its own file, and they all expose
//! the same interface: `list_sources` and `Session::start`.

use serde::Serialize;
use std::sync::atomic::{AtomicU32, Ordering};

#[cfg(windows)]
mod gpu;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::gpu::Frames;
#[cfg(windows)]
pub use self::windows::{Session, list_sources};

#[cfg(not(windows))]
mod unsupported;
#[cfg(not(windows))]
pub use self::unsupported::{Frames, Session, list_sources};

#[derive(Serialize)]
pub struct Source {
    /// `monitor:1` or `window:<handle>`.
    pub id: String,
    pub kind: SourceKind,
    pub name: String,
    pub detail: String,
    /// A minimized window produces no picture.
    pub minimized: bool,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    Monitor,
    Window,
}

/// Requested frames per second: 30 or 60. Applies to newly started shares.
static FPS: AtomicU32 = AtomicU32::new(30);

pub fn fps() -> u32 {
    FPS.load(Ordering::Relaxed)
}

pub fn set_fps(fps: u32) {
    FPS.store(if fps == 60 { 60 } else { 30 }, Ordering::Relaxed);
}

/// Called when the source goes away (for example, the window is closed).
pub type ClosedSink = Box<dyn FnMut() + Send>;

/// Size and number of a frame that was read back.
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub sequence: u32,
}
