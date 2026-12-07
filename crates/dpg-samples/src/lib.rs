//! Audio files to ready-to-play drum sounds: decoded, resampled to the
//! device's rate, trimmed and levelled, off the audio thread. Takes bytes,
//! not paths - Android hands the app a content link, not a file. Also the
//! Sound menu's presets, synthesized.

mod clicks;
mod decode;
mod dsp;
mod kit;
mod level;
mod presets;
mod resample;
mod trim;

#[cfg(test)]
mod test_audio;

pub use clicks::{ClickSound, click_sample};
pub use decode::{DecodeError, MAX_SECONDS};
pub use dsp::db_to_gain;
pub use kit::{Kit, LoadError, SampleFile, Sound};
pub use presets::{Preset, preset_sound};
pub use resample::ResampleError;
