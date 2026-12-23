use super::Hub;
use crate::capture::Frames;
use std::sync::Arc;

pub struct Encoder;

impl Encoder {
    pub fn new(_hub: Hub, _frames: Arc<Frames>) -> Self {
        Self
    }
}
