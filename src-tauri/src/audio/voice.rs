//! The microphone of a device. Its sound is played into a virtual cable, a driver the user
//! installs; the other end of the cable is a microphone that every program can choose.

use super::opus::Decoder;
use super::{CHANNELS, Player, RATE, virtual_cable};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

const fn samples(milliseconds: usize) -> usize {
    RATE as usize / 1000 * milliseconds * CHANNELS
}

/// Collected before playing starts, so that packets may arrive unevenly.
const START_AT: usize = samples(50);
/// More than this has piled up: skip ahead instead of lagging behind.
const TOO_MUCH: usize = samples(200);
/// Longer gaps are left silent.
const MAX_FILLED: u16 = 5;
const START_LIMIT: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Queue {
    samples: VecDeque<f32>,
    playing: bool,
}

impl Queue {
    fn add(&mut self, samples: &[f32]) {
        self.samples.extend(samples);
        if self.samples.len() > TOO_MUCH {
            self.samples.drain(..self.samples.len() - START_AT);
        }
    }

    /// Fills `out`, with silence if there is not enough.
    fn take(&mut self, out: &mut [f32]) {
        if !self.playing && self.samples.len() >= START_AT {
            self.playing = true;
        }
        if self.playing && self.samples.len() < out.len() {
            self.playing = false;
        }
        for sample in out {
            *sample = if self.playing {
                self.samples.pop_front().unwrap_or(0.0)
            } else {
                0.0
            };
        }
    }
}

pub struct Voice {
    decoder: Decoder,
    queue: Arc<Mutex<Queue>>,
    stopped: Arc<AtomicBool>,
    /// Number of the last packet.
    last: Option<u16>,
}

impl Voice {
    /// Opens the virtual cable.
    pub fn start() -> Result<Self, String> {
        let cable = virtual_cable().ok_or("no virtual audio cable is installed")?;
        let voice = Self {
            decoder: Decoder::new()?,
            queue: Arc::default(),
            stopped: Arc::default(),
            last: None,
        };
        let (queue, stopped) = (voice.queue.clone(), voice.stopped.clone());
        let (sender, opened) = mpsc::channel();
        std::thread::spawn(move || {
            let mut player = match Player::open(&cable) {
                Ok(player) => player,
                Err(error) => {
                    let _ = sender.send(Err(error));
                    return;
                }
            };
            let _ = sender.send(Ok(()));
            while !stopped.load(Ordering::Relaxed) {
                if let Err(error) = player.write(|out| queue.lock().unwrap().take(out)) {
                    eprintln!("the microphone stopped: {error}");
                    break;
                }
            }
        });
        opened
            .recv_timeout(START_LIMIT)
            .map_err(|error| error.to_string())??;
        Ok(voice)
    }

    /// Plays a packet. `number` counts them, and starts again at 0 after 65535.
    pub fn play(&mut self, number: u16, packet: &[u8]) {
        let ahead = self.last.map_or(1, |last| number.wrapping_sub(last));
        // Too late, or here already.
        if ahead == 0 || ahead > u16::MAX / 2 {
            return;
        }
        self.last = Some(number);
        let lost = (ahead - 1).min(MAX_FILLED);
        for packet in (0..lost).map(|_| None).chain([Some(packet)]) {
            if let Ok(samples) = self.decoder.decode(packet) {
                self.queue.lock().unwrap().add(&samples);
            }
        }
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::opus::Encoder;

    #[test]
    fn queue_waits_then_plays_and_never_lags_behind() {
        let mut queue = Queue::default();
        let mut out = vec![1.0; samples(10)];
        queue.add(&vec![0.5; samples(20)]);
        queue.take(&mut out);
        assert!(out.iter().all(|s| *s == 0.0));
        queue.add(&vec![0.5; samples(40)]);
        queue.take(&mut out);
        assert!(out.iter().all(|s| *s == 0.5));
        queue.add(&vec![0.5; samples(500)]);
        assert_eq!(queue.samples.len(), START_AT);
    }

    #[test]
    fn a_tone_survives_encoding_and_a_lost_packet() {
        let (mut encoder, mut decoder) = (Encoder::new().unwrap(), Decoder::new().unwrap());
        let tone: Vec<f32> = (0..samples(20) / CHANNELS)
            .flat_map(|i| [(i as f32 * 0.0576).sin() * 0.5; CHANNELS])
            .collect();
        let mut loudest = 0f32;
        for number in 0..10 {
            let packet = encoder.encode(&tone).unwrap();
            let decoded = decoder
                .decode((number != 5).then_some(&packet[..]))
                .unwrap();
            assert_eq!(decoded.len(), samples(20));
            loudest = decoded.iter().fold(loudest, |max, s| max.max(s.abs()));
        }
        assert!((0.4..0.7).contains(&loudest), "{loudest}");
        assert!(decoder.decode(Some(&[0xFF; 3])).is_err());
    }
}
