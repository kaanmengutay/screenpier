//! Small JPEG preview shown in the window on the computer. Made only when the
//! interface asks for one.

use crate::capture::Frames;
use jpeg_encoder::{ColorType, Encoder};

pub fn jpeg(frames: &Frames, max_width: u32) -> Option<Vec<u8>> {
    let mut pixels = Vec::new();
    let image = frames.bgra(max_width, &mut pixels)?;
    let mut jpeg = Vec::new();
    Encoder::new(&mut jpeg, 70)
        .encode(
            &pixels,
            image.width as u16,
            image.height as u16,
            ColorType::Bgra,
        )
        .ok()?;
    Some(jpeg)
}
