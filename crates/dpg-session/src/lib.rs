//! The screen's state and every command, between the UI and the engine:
//! what happens when a button is pressed, testable without Tauri or a
//! device. The UI sends a [`Command`] and renders the [`Snapshot`] it gets
//! back.

mod command;
mod kits;
mod names;
mod notation;
mod parts;
mod playhead;
mod session;
mod snapshot;

#[cfg(test)]
mod test_util;

pub use command::{Command, Fader};
pub use kits::{KitEntry, Layer, Library, NeedsNormal, Sample, Samples, UserKit};
pub use names::{
    ClickSoundName, CrashName, FeelName, HiHatAccentsName, InstrumentName, KindName, PresetName,
    PulseName, SubdivisionName,
};
pub use notation::{CountView, Event, Group, Notation, NoteHit, Tuplet, notation};
pub use parts::{Ladder, MAX_COUNT, Parts, RANDOM_COUNT, Set};
pub use playhead::{Glide, LIGHT_SECONDS, Lit, MAX_GLIDE, Playhead, blink, lights, locate};
pub use session::{BACKGROUND, Session, View};
pub use snapshot::{
    BarSkipView, ChannelView, EditorView, HiHatView, HitView, KickView, KitError, KitView, LIMITS,
    Limits, MixerView, SamplesView, Snapshot, SnareView,
};
