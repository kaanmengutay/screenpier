//! Mutes the computer's speakers while only the devices should be heard.
//!
//! Windows remembers a mute, so what was muted is also written to a file: if the app or
//! the computer stops without warning, the next start gives the sound back.

use super::{speakers, virtual_cable};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// How often to look whether other speakers, such as headphones, are in use now.
const LOOK_EVERY: Duration = Duration::from_secs(1);

static FILE: OnceLock<PathBuf> = OnceLock::new();
static STATE: Mutex<State> = Mutex::new(State {
    holders: 0,
    speakers: Vec::new(),
});

struct State {
    /// Sessions that want silence.
    holders: usize,
    /// Speakers seen during this silence.
    speakers: Vec<Speaker>,
}

pub struct Speaker {
    pub id: String,
    /// The user had muted these; they stay muted afterwards.
    pub was_muted: bool,
}

/// Remembers where to keep the list, and gives back sound that an earlier run left muted.
pub fn setup(folder: &Path) {
    let file = folder.join("muted-speakers.txt");
    if let Ok(left) = std::fs::read_to_string(&file) {
        for id in left.lines() {
            speakers::unmute(id);
        }
        let _ = std::fs::remove_file(&file);
    }
    let _ = FILE.set(file);
}

/// Speakers are muted while at least one of these exists.
pub struct Silence {
    looked: Option<Instant>,
}

impl Silence {
    pub fn new() -> Self {
        STATE.lock().unwrap().holders += 1;
        Self { looked: None }
    }

    /// Mutes the speakers in use. Each is muted once: whoever turns the sound back on
    /// by hand keeps it.
    pub fn keep(&mut self) {
        if self.looked.is_some_and(|at| at.elapsed() < LOOK_EVERY) {
            return;
        }
        self.looked = Some(Instant::now());
        let mut state = STATE.lock().unwrap();
        // Nobody hears the virtual cable; muting it would silence a device used as microphone.
        let cable = virtual_cable();
        for id in speakers::in_use() {
            if cable.as_ref() == Some(&id) {
                continue;
            }
            if state.speakers.iter().any(|s| s.id == id) {
                continue;
            }
            let was_muted = speakers::is_muted(&id);
            state.speakers.push(Speaker { id, was_muted });
            // Written before muting, so that a crash in between does no harm.
            write(&state.speakers);
            let new = state.speakers.last().unwrap();
            if !was_muted {
                speakers::mute(&new.id);
            }
        }
    }
}

impl Drop for Silence {
    fn drop(&mut self) {
        let mut state = STATE.lock().unwrap();
        state.holders -= 1;
        if state.holders == 0 {
            give_back(&mut state);
        }
    }
}

/// Before the program ends: threads are stopped then without dropping anything.
pub fn restore_speakers() {
    if let Ok(mut state) = STATE.lock() {
        give_back(&mut state);
    }
}

fn give_back(state: &mut State) {
    if state.speakers.is_empty() {
        return;
    }
    for speaker in state.speakers.drain(..) {
        if !speaker.was_muted {
            speakers::unmute(&speaker.id);
        }
    }
    if let Some(file) = FILE.get() {
        let _ = std::fs::remove_file(file);
    }
}

fn write(speakers: &[Speaker]) {
    let muted: Vec<&str> = speakers
        .iter()
        .filter(|s| !s.was_muted)
        .map(|s| s.id.as_str())
        .collect();
    if let Some(file) = FILE.get()
        && !muted.is_empty()
    {
        let _ = std::fs::write(file, muted.join("\n"));
    }
}
