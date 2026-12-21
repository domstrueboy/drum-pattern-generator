//! The screen's state and every command, between the UI and the engine:
//! what happens when a button is pressed, testable without Tauri or a
//! device. The UI sends a [`Command`] and renders the [`Snapshot`] it gets
//! back.

mod command;
mod groove_file;
mod groove_folder;
mod id_folder;
mod kit_files;
mod kit_folder;
mod names;
mod notation;
mod parts;
mod playhead;
mod preset_edits;
mod session;
mod session_grooves;
mod session_kit;
mod settings;
mod snapshot;
mod state;
mod taps;
mod user_kit;
mod whole_file;

#[cfg(test)]
mod test_util;

pub use command::{Command, Fader, SwingNotes};
pub use groove_file::{
    EditFile, GROOVE_VERSION, GrooveError, GrooveFile, HitFile, PartsFile, RandomFile, SwingFile,
    TappedFile, TapsFile,
};
pub use groove_folder::{GrooveEntry, GrooveFolder};
pub use kit_folder::{KitEntry, KitFolder};
pub use names::{
    ClickSoundName, CountName, CrashName, FeelName, HiHatAccentsName, InstrumentName, KindName,
    PresetName, PulseName, SubdivisionName, SyllableName,
};
pub use notation::{CountView, Event, Group, Notation, NoteHit, Tuplet, notation};
pub use parts::{
    GHOST_RANDOM_COUNT, KICK_RANDOM_COUNT, Ladder, MAX_COUNT, MAX_VARIANTS, Parts, Random,
    RandomPart, RandomStep,
};
pub use playhead::{Glide, LIGHT_SECONDS, Lit, MAX_GLIDE, Playhead, blink, lights};
pub use preset_edits::PresetEdits;
pub use session::Session;
pub use settings::{Corners, Language, Rotation, Theme, View};
pub use snapshot::{
    AppSnapshot, BarSkipView, ChannelView, FilesView, GroovesError, HiHatView, KickView, KitError,
    KitView, LIMITS, Limits, MixerView, OpenGrooveView, RandomView, SamplesView, Snapshot,
    SnareView,
};
pub use state::{MetronomeFile, MixerFile, STATE_VERSION, StateFile};
pub use user_kit::{Layer, NeedsNormal, Sample, Samples, UserKit};
pub use whole_file::write_whole;
