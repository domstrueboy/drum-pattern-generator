//! Plays grooves: what sounds when, how loud, on the audio thread. Knows
//! no device - it fills the blocks `dpg-hal` hands it.

mod clicks;
mod clock;
mod engine;
mod metronome;
mod mix;
mod remote;
mod rules;
mod swing;
mod tap;
mod voices;

pub use clock::{BPM_MAX, BPM_MIN};
pub use engine::{DEFAULT_BPM, Engine};
pub use metronome::{Click, Subdivision, click_at};
pub use mix::{CHANNELS, Channel, MixControls, MixSettings, gains};
pub use remote::{Remote, WrongRate};
pub use rules::{BarSkip, CrashRule, hits_at};
pub use swing::{DOTTED, STRAIGHT, Swing, TRIPLET};
