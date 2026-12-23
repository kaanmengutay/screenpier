use super::{ClosedSink, Image, Source};
use std::sync::Arc;

fn message() -> String {
    crate::i18n::tr(
        "Ekran yakalama bu işletim sisteminde henüz desteklenmiyor",
        "Screen capture is not supported on this operating system yet",
    )
    .into()
}

pub struct Frames;

impl Frames {
    pub fn new(_arrived: impl Fn() + Send + Sync + 'static) -> Self {
        Self
    }

    pub fn sequence(&self) -> u32 {
        0
    }

    pub fn take_count(&self) -> u32 {
        0
    }

    pub fn bgra(&self, _max_width: u32, _pixels: &mut Vec<u8>) -> Option<Image> {
        None
    }
}

pub struct Session;

impl Session {
    pub fn start(
        _source_id: &str,
        _frames: Arc<Frames>,
        _on_closed: ClosedSink,
    ) -> Result<Self, String> {
        Err(message())
    }

    pub fn stop(self) {}
}

pub fn list_sources() -> Result<Vec<Source>, String> {
    Err(message())
}
