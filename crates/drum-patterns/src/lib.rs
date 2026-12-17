//! Drum patterns and the rules that generate them. Pure: no audio, no UI,
//! no I/O, so both this app and looper-pedal's drum machine can use it.

mod count;
mod ghost_notes;
mod groove;
mod hi_hat;
mod kick;
mod konnakol;
mod ladder;
mod pattern;
mod pins;
mod snare;
mod spread;
mod time;

pub use count::{CountLabel, CountMark, count};
pub use ghost_notes::{GHOST_LEVELS, ghost_notes, ghost_notes_random};
pub use groove::Groove;
pub use hi_hat::{HI_HAT_DENSITY, HiHatAccents, hi_hat_accents, hi_hat_pulse, hi_hat_random};
pub use kick::{EXTRA_KICK_LEVELS, base_kicks, extra_kicks, kick_random};
pub use konnakol::{KonnakolMark, Syllable, konnakol};
pub use pattern::{Hit, HitKind, Instrument, MAX_BARS, Pattern, PatternError};
pub use pins::Pins;
pub use snare::{Feel, snare, snare_accents, snare_accents_random, snare_feel};
pub use time::{Grid, NoteValue, TICKS_PER_QUARTER, TimeSignature};
