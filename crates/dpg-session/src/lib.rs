//! The screen's state and every command, between the UI and the engine:
//! what happens when a button is pressed, testable without Tauri or a
//! device. The UI sends a [`Command`] and renders the [`Snapshot`] it gets
//! back.

mod command;
mod groove;
mod grooves;
mod kits;
mod names;
mod notation;
mod parts;
mod playhead;
mod session;
mod snapshot;
mod state;

#[cfg(test)]
mod test_util;

pub use command::{Command, Fader};
pub use groove::{GROOVE_VERSION, GrooveError, GrooveFile, HistoryFile, HitFile, PartsFile};
pub use grooves::{GrooveEntry, Grooves};
pub use kits::{KitEntry, Layer, Library, NeedsNormal, Sample, Samples, UserKit};
pub use names::{
    ClickSoundName, CrashName, FeelName, HiHatAccentsName, InstrumentName, KindName, PresetName,
    PulseName, SubdivisionName,
};
pub use notation::{CountView, Event, Group, Notation, NoteHit, Tuplet, notation};
pub use parts::{
    GHOST_RANDOM_COUNT, HISTORY, KICK_RANDOM_COUNT, Ladder, MAX_COUNT, Parts, Random, RandomPart,
    RandomStep,
};
pub use playhead::{Glide, LIGHT_SECONDS, Lit, MAX_GLIDE, Playhead, blink, lights};
pub use session::{Language, Rotation, Session, Theme, View};
pub use snapshot::{
    BarSkipView, ChannelView, EditorView, GroovesError, HiHatView, HitView, KickView, KitError,
    KitView, LIMITS, Limits, MixerView, RandomView, SamplesView, Snapshot, SnareView,
};
pub use state::{MetronomeFile, MixerFile, STATE_VERSION, StateFile};
