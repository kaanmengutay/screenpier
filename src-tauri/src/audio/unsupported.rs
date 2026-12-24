pub struct Recorder;

impl Recorder {
    pub fn start(_source_id: &str) -> Result<Self, String> {
        Err("sound is not supported on this system yet".into())
    }

    pub fn read(&mut self, _samples: &mut Vec<f32>) -> Result<(), String> {
        Ok(())
    }
}

pub struct Player;

impl Player {
    pub fn open(_id: &str) -> Result<Self, String> {
        Err("sound is not supported on this system yet".into())
    }

    pub fn write(&mut self, _fill: impl FnMut(&mut [f32])) -> Result<(), String> {
        Ok(())
    }
}

pub fn virtual_cable() -> Option<String> {
    None
}

pub mod speakers {
    pub fn in_use() -> Vec<String> {
        Vec::new()
    }

    pub fn is_muted(_id: &str) -> bool {
        false
    }

    pub fn mute(_id: &str) {}

    pub fn unmute(_id: &str) {}
}
