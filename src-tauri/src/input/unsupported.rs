use super::Input;

#[derive(Clone, Copy)]
pub struct Screen;

impl Screen {
    /// `None`: this source cannot be controlled.
    pub fn of(_source_id: &str) -> Option<Self> {
        None
    }
}

pub struct Pointer;

impl Pointer {
    pub fn new(_screen: Screen) -> Self {
        Self
    }

    pub fn apply(&mut self, _input: Input) {}

    pub fn release(&mut self) {}

    pub fn holding(&self) -> bool {
        false
    }
}
