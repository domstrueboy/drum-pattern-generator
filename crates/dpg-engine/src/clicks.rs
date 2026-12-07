//! The metronome's sounds, held for the audio thread: every sound's two
//! samples, made by `dpg-samples` when the engine is built.

use dpg_samples::{ClickSound, click_sample, db_to_gain};

use crate::metronome::{Click, SUBDIVISION_DB};

#[cfg(test)]
#[path = "clicks_tests.rs"]
mod tests;

/// `sound` as the byte an atomic keeps.
pub(crate) fn click_sound_to_u8(sound: ClickSound) -> u8 {
    sound.index() as u8
}

/// The byte read back; out of range reads as the last sound.
pub(crate) fn click_sound_from_u8(byte: u8) -> ClickSound {
    ClickSound::ALL[usize::from(byte).min(ClickSound::ALL.len() - 1)]
}

/// Every sound's two samples: the bar's first beat, then the others.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Clicks {
    sounds: Vec<[Vec<f32>; 2]>,
}

impl Clicks {
    pub(crate) fn new(rate: u32) -> Self {
        Self {
            sounds: ClickSound::ALL
                .iter()
                .map(|&sound| {
                    [
                        click_sample(sound, rate, true),
                        click_sample(sound, rate, false),
                    ]
                })
                .collect(),
        }
    }

    /// What `click` plays in `sound`: a sample and its gain.
    pub(crate) fn sound(&self, sound: ClickSound, click: Click) -> (&[f32], f32) {
        let [high, low] = &self.sounds[sound.index()];
        match click {
            Click::Bar => (high, 1.0),
            Click::Beat => (low, 1.0),
            Click::Between => (low, db_to_gain(SUBDIVISION_DB)),
        }
    }
}
