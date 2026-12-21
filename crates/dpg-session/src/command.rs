//! Every button and fader on the screen, as one command each. The UI sends
//! them as JSON: `{"type": "pulse", "value": "8."}`.

use serde::Deserialize;

use crate::names::{
    ClickSoundName, CrashName, FeelName, HiHatAccentsName, InstrumentName, KindName, PresetName,
    PulseName, SubdivisionName,
};
use crate::parts::{RandomPart, RandomStep};
use crate::settings::{Corners, Language, Rotation, Theme, View};
use crate::user_kit::Layer;

#[cfg(test)]
#[path = "command_tests.rs"]
mod tests;

/// A fader on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Fader {
    /// The metronome's clicks.
    Metronome,
    /// One instrument's own fader.
    #[serde(untagged)]
    Instrument(InstrumentName),
}

/// Which notes a swing slider moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum SwingNotes {
    /// The 8th between two beats.
    Eighths,
    /// The 16th between two 8ths.
    Sixteenths,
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
    /// The metronome's sound.
    MetronomeSound {
        /// One of the six clicks.
        sound: ClickSoundName,
    },
    /// The kit's style, from the Sound menu: every instrument at once.
    SoundPreset {
        /// The style.
        preset: PresetName,
    },
    /// Plays a saved kit of the user's own.
    SoundKit {
        /// The kit.
        id: u32,
    },
    /// The saved kit playing: the preset where it has no file. Kept at
    /// once.
    KitFill {
        /// The preset.
        preset: PresetName,
    },
    /// The kit playing - a preset too: takes a file away, kept at once;
    /// the preset plays instead of a normal sample, the normal sample
    /// instead of a ghost.
    ClearSample {
        /// Whose file.
        instrument: InstrumentName,
        /// Which of its two.
        layer: Layer,
    },
    /// Copies the kit playing - a preset with its edits - files and all,
    /// as a new saved kit, which then plays.
    CopyKit {
        /// What the Sound menu will list it as.
        name: String,
    },
    /// Gives a saved kit a new name.
    RenameKit {
        /// The kit.
        id: u32,
        /// What the Sound menu will list it as.
        name: String,
    },
    /// Deletes a saved kit.
    DeleteKit {
        /// The kit.
        id: u32,
    },
    /// Deletes every preset's edits: each plays its factory sounds again.
    RestorePresets,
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
    /// A swing slider, or its Swing or Shuffle button: where the second
    /// note of each pair plays.
    Swing {
        /// The 8ths' slider or the 16ths'.
        notes: SwingNotes,
        /// A share of the pair: 0.5 straight to 0.75, the triplet at 2/3.
        place: f32,
    },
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
    /// A note set by hand: tapped in, changed or tapped away. The part
    /// it belongs to follows - its count changes - and nothing else moves.
    Note {
        /// The drum: hi-hat, snare or kick.
        instrument: InstrumentName,
        /// Ticks from the pattern's start.
        tick: u32,
        /// How hard; `null` takes the note away.
        #[serde(default)]
        kind: Option<KindName>,
    },
    /// Takes away the notes between the 8ths, so Edit's grid can be 8ths.
    ClearSixteenths,
    /// Saves the groove playing as a new saved groove.
    SaveGroove {
        /// What the Grooves menu will list it as.
        name: String,
    },
    /// Saves the groove playing over a saved groove, under its name.
    SaveGrooveOver {
        /// The groove.
        id: u32,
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
    /// Settings' corners.
    Corners {
        /// Square, Rounded or Round.
        corners: Corners,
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
