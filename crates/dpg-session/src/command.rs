//! Every button and fader on the screen, as one command each. The UI sends
//! them as JSON: `{"type": "pulse", "value": "8."}`.

use serde::Deserialize;

use crate::names::{
    CrashName, FeelName, HiHatAccentsName, InstrumentName, PresetName, PulseName, SubdivisionName,
};
use crate::parts::{RandomPart, RandomStep};
use crate::settings::{Language, Rotation, Theme, View};
use crate::user_kit::Layer;

#[cfg(test)]
#[path = "command_tests.rs"]
mod tests;

/// A fader on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Fader {
    /// Over every drum.
    Drums,
    /// The metronome's clicks.
    Metronome,
    /// One instrument's own fader.
    #[serde(untagged)]
    Instrument(InstrumentName),
}

/// What the user did.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Command {
    /// Start, or Stop while playing.
    StartStop,
    /// Sets the tempo.
    Bpm {
        /// Beats a minute, kept to 30-300.
        bpm: f64,
    },
    /// BPM - or +.
    NudgeBpm {
        /// Beats a minute to add; negative to take away.
        by: f64,
    },
    /// Tap tempo.
    Tap,
    /// Turns the metronome on or off.
    Metronome,
    /// Turns every drum on or off, so the metronome can play alone.
    Drums,
    /// The metronome's clicks a beat.
    Subdivision {
        /// `4`, `8`, `8t` or `16`.
        value: SubdivisionName,
    },
    /// The metronome's next sound; after the last, the first.
    MetronomeSound,
    /// The kit's style, from the Sound menu: every instrument at once.
    /// Closes the kit editor without saving.
    SoundPreset {
        /// The style.
        preset: PresetName,
    },
    /// Plays a saved kit of the user's own. Closes the kit editor without
    /// saving.
    SoundKit {
        /// The kit.
        id: u32,
    },
    /// Opens the kit editor on a new kit: no files, the preset playing now
    /// throughout.
    NewKit,
    /// Opens the kit editor on a saved kit.
    EditKit {
        /// The kit.
        id: u32,
    },
    /// In the kit editor: the preset playing where there's no file.
    KitFill {
        /// The preset.
        preset: PresetName,
    },
    /// In the kit editor: takes a file away; the preset plays instead of a
    /// normal sample, the normal sample instead of a ghost.
    ClearSample {
        /// Whose file.
        instrument: InstrumentName,
        /// Which of its two.
        layer: Layer,
    },
    /// Saves the kit in the editor under `name`, and keeps playing it.
    SaveKit {
        /// What the Sound menu will list it as.
        name: String,
    },
    /// Closes the kit editor without saving; the kit from before plays.
    CancelKit,
    /// Deletes a saved kit.
    DeleteKit {
        /// The kit.
        id: u32,
    },
    /// The pattern's length.
    Bars {
        /// 1 to 4.
        count: u8,
    },
    /// Stacked or scrolled bars.
    View {
        /// How the bars are laid out.
        view: View,
    },
    /// Bar skip on, playing `play` bars and silencing `skip`.
    BarSkip {
        /// Bars heard.
        play: u8,
        /// Bars silent.
        skip: u8,
    },
    /// Bar skip off.
    BarSkipOff,
    /// Where the crash plays.
    Crash {
        /// Never, once at the start, or every few bars.
        rule: CrashName,
    },
    /// The hi-hat pulse, played in full.
    Pulse {
        /// `4`, `8`, `16`, `4t`, `8t`, `16t`, `4.` or `8.`.
        value: PulseName,
    },
    /// A press of a part's Random buttons.
    Random {
        /// Whose Random.
        part: RandomPart,
        /// A fresh variant, or back or on through those heard.
        step: RandomStep,
    },
    /// The hi-hat's Density.
    Density {
        /// Off-beat hits kept, in percent.
        percent: u8,
    },
    /// Where the hi-hat is accented.
    HiHatAccents {
        /// Off, on the beats or on the и.
        accents: HiHatAccentsName,
    },
    /// The snare's time feel.
    Feel {
        /// `basic`, `half` or `double`.
        feel: FeelName,
    },
    /// Snare accents a bar.
    Accents {
        /// Accents a bar.
        count: u8,
    },
    /// Accents' Generate: one bar's, repeated in every bar.
    GenerateAccents,
    /// Ghost notes a bar.
    Ghosts {
        /// Ghost notes a bar.
        count: u8,
    },
    /// Ghost notes' Generate.
    GenerateGhosts,
    /// How many ghost notes Random spreads over the whole pattern.
    GhostRandomCount {
        /// 1 to 16.
        count: u8,
    },
    /// How many kicks Random adds to each bar's 1, over the whole
    /// pattern.
    KickRandomCount {
        /// 1 to 16.
        count: u8,
    },
    /// Base kicks a bar.
    BaseKicks {
        /// Kicks a bar.
        count: u8,
    },
    /// Base kicks' Generate.
    GenerateBaseKicks,
    /// Extra kicks a bar.
    ExtraKicks {
        /// Kicks a bar.
        count: u8,
    },
    /// Extra kicks' Generate.
    GenerateExtraKicks,
    /// Saves the groove playing as a new saved groove.
    SaveGroove {
        /// What the Grooves menu will list it as.
        name: String,
    },
    /// Opens a saved groove; it plays at once if playing.
    OpenGroove {
        /// The groove.
        id: u32,
    },
    /// Deletes a saved groove.
    DeleteGroove {
        /// The groove.
        id: u32,
    },
    /// Play with the screen off, in Settings.
    ScreenOff {
        /// On: playing goes on in the background. Off: it stops there.
        on: bool,
    },
    /// The screen's language, in Settings.
    Language {
        /// The phone's, or one chosen.
        language: Language,
    },
    /// The padlock in the corner: holds the screen where it is, or lets
    /// it turn with the phone.
    RotationLock {
        /// Where to hold it; `None` lets it turn.
        rotation: Option<Rotation>,
    },
    /// Settings' theme.
    Theme {
        /// The colours.
        theme: Theme,
    },
    /// Moves a fader.
    Fader {
        /// Which fader.
        fader: Fader,
        /// 0 to 1.
        position: f32,
    },
    /// Turns an instrument's solo on or off.
    Solo {
        /// The instrument.
        instrument: InstrumentName,
    },
    /// Turns an instrument's mute on or off.
    Mute {
        /// The instrument.
        instrument: InstrumentName,
    },
}
