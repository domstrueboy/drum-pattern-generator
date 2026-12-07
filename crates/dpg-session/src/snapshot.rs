//! What the screen shows, sent whole after every command. Names follow
//! the UI's (camelCase), values the spec's menus.

use dpg_engine::Channel;
use drum_patterns::Instrument;
use serde::{Deserialize, Serialize};

use crate::groove_folder::GrooveEntry;
use crate::kit_folder::KitEntry;
use crate::names::{
    ClickSoundName, CrashName, FeelName, HiHatAccentsName, InstrumentName, PresetName, PulseName,
    SubdivisionName,
};
use crate::notation::{Notation, notation};
use crate::parts::Random;
use crate::session::Session;
use crate::settings::{Language, Rotation, Theme, View};
use crate::user_kit::Samples;

#[cfg(test)]
#[path = "snapshot_tests.rs"]
mod tests;

/// What every call from the UI returns: the output's state, always, and
/// the session's once an output has opened. The shell fills it in.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct AppSnapshot {
    /// Counts the snapshots in the order they were taken, so the UI can
    /// drop one that arrives after a newer one.
    pub seq: u32,
    /// Why there's no sound, if there isn't.
    pub error: Option<String>,
    /// The output device's name.
    pub device: String,
    /// The output's sample rate.
    pub rate: u32,
    /// The output's latency, in milliseconds.
    pub latency_ms: f64,
    /// Blocks the output missed since it opened.
    pub xruns: u32,
    /// The session; `None` until an output has opened.
    pub session: Option<Snapshot>,
}

/// The whole screen's state.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct Snapshot {
    /// Whether the groove plays.
    pub playing: bool,
    /// Beats a minute.
    pub bpm: f64,
    /// Whether the metronome clicks.
    pub metronome: bool,
    /// The metronome's clicks a beat.
    pub subdivision: SubdivisionName,
    /// The metronome's sound.
    pub metronome_sound: ClickSoundName,
    /// The kit chosen in the Sound menu; what Cancel goes back to while
    /// the editor is open.
    pub kit: KitView,
    /// The user's saved kits, listed after the presets.
    pub kits: Vec<KitEntry>,
    /// The kit editor, while open; its kit is the one playing.
    pub editor: Option<EditorView>,
    /// Why the last kit command failed, until the next command.
    pub kit_error: Option<KitError>,
    /// The user's saved grooves, oldest first.
    pub grooves: Vec<GrooveEntry>,
    /// Why the last Grooves menu command failed, until the next command.
    pub grooves_error: Option<GroovesError>,
    /// The pattern's length in bars.
    pub bars: u8,
    /// Stacked or scrolled bars.
    pub view: View,
    /// Settings' theme.
    pub theme: Theme,
    /// Settings' Play with the screen off.
    pub screen_off: bool,
    /// Settings' language.
    pub language: Language,
    /// Where the screen is held; `None` while it turns with the phone.
    pub rotation_lock: Option<Rotation>,
    /// Bar skip, when on.
    pub bar_skip: Option<BarSkipView>,
    /// Where the crash plays.
    pub crash: CrashName,
    /// The Hi-hat submenu.
    pub hi_hat: HiHatView,
    /// The Snare submenu.
    pub snare: SnareView,
    /// The Kick submenu.
    pub kick: KickView,
    /// The faders, solos and mutes.
    pub mixer: MixerView,
    /// Ticks a beat (12 in 4/4).
    pub ticks_per_beat: u32,
    /// Ticks a bar (48 in 4/4).
    pub ticks_per_bar: u32,
    /// The pattern spelled as notation, ready to draw.
    pub notation: Notation,
    /// How far the menus' counts and levels go.
    pub limits: Limits,
}

/// The menus' ranges, so the UI never keeps its own copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct Limits {
    /// Most ghost notes, accents or kicks a bar.
    pub count: u8,
    /// Ghost notes' top level.
    pub ghost_levels: u8,
    /// Extra kicks' top level.
    pub extra_kick_levels: u8,
}

/// The ranges `dpg-session` and `drum-patterns` keep to.
pub const LIMITS: Limits = Limits {
    count: crate::parts::MAX_COUNT,
    ghost_levels: drum_patterns::GHOST_LEVELS,
    extra_kick_levels: drum_patterns::EXTRA_KICK_LEVELS,
};

/// Bar skip's choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct BarSkipView {
    /// Bars heard.
    pub play: u8,
    /// Bars silent.
    pub skip: u8,
}

/// The Hi-hat submenu's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct HiHatView {
    /// The pulse.
    pub pulse: PulseName,
    /// Random, playing instead of the full pulse while on.
    pub random: RandomView,
    /// Off-beat hits Random keeps, in percent.
    pub density: u8,
    /// Where the hits are accented.
    pub accents: HiHatAccentsName,
}

/// The Snare submenu's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct SnareView {
    /// The time feel.
    pub feel: FeelName,
    /// Accents a bar.
    pub accents: u8,
    /// Ghost notes a bar.
    pub ghosts: u8,
    /// The ghost notes' level, from 1.
    pub ghost_level: u8,
    /// Accents' Random.
    pub accent_random: RandomView,
    /// Ghost notes Random spreads over the whole pattern.
    pub ghost_random_count: u8,
    /// Ghost notes' Random.
    pub ghost_random: RandomView,
}

/// A part's Random, as its buttons show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct RandomView {
    /// Whether Random plays rather than the part's other rule.
    pub on: bool,
    /// Variants heard, the most it remembers.
    pub heard: u8,
    /// The one playing, from 0.
    pub index: u8,
}

impl From<&Random> for RandomView {
    fn from(r: &Random) -> Self {
        Self {
            on: r.on(),
            heard: r.len() as u8,
            index: r.index() as u8,
        }
    }
}

/// The Kick submenu's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct KickView {
    /// Base kicks a bar.
    pub base: u8,
    /// Extra kicks a bar.
    pub extra: u8,
    /// The extra kicks' level, from 1.
    pub extra_level: u8,
    /// Kicks Random adds to each bar's 1 over the whole pattern.
    pub random_count: u8,
    /// Random, playing instead of base and extra kicks while on.
    pub random: RandomView,
}

/// The faders, solos and mutes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct MixerView {
    /// The Drums fader, 0 to 1.
    pub drums: f32,
    /// The Drums toggle by Start.
    pub drums_on: bool,
    /// The Metronome fader, 0 to 1.
    pub metronome: f32,
    /// The hi-hat's fader and buttons.
    pub hi_hat: ChannelView,
    /// The snare's.
    pub snare: ChannelView,
    /// The kick's.
    pub kick: ChannelView,
}

/// One instrument's fader, S and M.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct ChannelView {
    /// 0 to 1.
    pub level: f32,
    /// Solo on.
    pub solo: bool,
    /// Mute on.
    pub mute: bool,
}

/// The kit chosen in the Sound menu: `{"preset": "rock"}` or
/// `{"saved": 3}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum KitView {
    /// A preset.
    Preset(PresetName),
    /// A saved kit, by id.
    Saved(u32),
}

/// The kit editor's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct EditorView {
    /// The saved kit being changed; `None` for a new kit.
    pub editing: Option<u32>,
    /// Its name so far: empty for a new kit.
    pub name: String,
    /// The preset playing where there's no file.
    pub fill: PresetName,
    /// The hi-hat's files.
    pub hi_hat: SamplesView,
    /// The snare's.
    pub snare: SamplesView,
    /// The kick's.
    pub kick: SamplesView,
    /// The crash's.
    pub crash: SamplesView,
}

/// One instrument's files in the editor, by the names they were picked
/// under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct SamplesView {
    /// The normal sample's file.
    pub normal: Option<String>,
    /// The ghost sample's file.
    pub ghost: Option<String>,
}

impl From<&Samples> for SamplesView {
    fn from(samples: &Samples) -> Self {
        Self {
            normal: samples.normal.as_ref().map(|s| s.name.clone()),
            ghost: samples.ghost.as_ref().map(|s| s.name.clone()),
        }
    }
}

/// Why a kit command failed; the UI words it. `detail` is the system's
/// own message, in English.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum KitError {
    /// An instrument's file couldn't be made into a sound.
    Load {
        /// Whose file.
        instrument: InstrumentName,
        /// Why.
        detail: String,
    },
    /// A ghost sample was picked before a normal one.
    NeedsNormal,
    /// Save without a name.
    NoName,
    /// A kit couldn't be saved, read or deleted.
    Storage {
        /// Why.
        detail: String,
    },
}

/// Why a Grooves menu command failed; the UI words it. `detail` is the
/// system's own message, in English.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum GroovesError {
    /// Save without a name.
    NoName,
    /// A groove couldn't be saved, read, opened or deleted.
    Storage {
        /// Why.
        detail: String,
    },
}

impl Session {
    /// What the screen shows now.
    pub fn snapshot(&self) -> Snapshot {
        let remote = &self.remote;
        let parts = &self.parts;
        let mix = remote.mix().snapshot();
        let channel = |c: Channel| ChannelView {
            level: mix.levels[c.index()],
            solo: mix.soloed(c),
            mute: mix.muted(c),
        };
        Snapshot {
            playing: remote.is_playing(),
            bpm: remote.bpm(),
            metronome: remote.metronome(),
            subdivision: remote.subdivision().into(),
            metronome_sound: remote.click_sound().into(),
            kit: self.snapshot_kit(),
            kits: self.kits.clone(),
            editor: self.editor.as_ref().map(|e| {
                let samples = |i: Instrument| e.kit.samples(i).into();
                EditorView {
                    editing: e.editing,
                    name: e.kit.name.clone(),
                    fill: e.kit.fill.into(),
                    hi_hat: samples(Instrument::HiHat),
                    snare: samples(Instrument::Snare),
                    kick: samples(Instrument::Kick),
                    crash: samples(Instrument::Crash),
                }
            }),
            kit_error: self.kit_error.clone(),
            grooves: self.groove_list.clone(),
            grooves_error: self.grooves_error.clone(),
            bars: parts.bars,
            view: self.view,
            theme: self.theme,
            screen_off: self.screen_off,
            language: self.language,
            rotation_lock: self.rotation_lock,
            bar_skip: remote.bar_skip().map(|s| BarSkipView {
                play: s.play(),
                skip: s.skip(),
            }),
            crash: remote.crash().into(),
            hi_hat: HiHatView {
                pulse: parts.pulse.into(),
                random: (&parts.hi_hat_random).into(),
                density: parts.density,
                accents: parts.hi_hat_accents.into(),
            },
            snare: SnareView {
                feel: parts.feel.into(),
                accents: parts.accents,
                ghosts: parts.ghosts.count(),
                ghost_level: parts.ghosts.level(),
                accent_random: (&parts.accent_random).into(),
                ghost_random_count: parts.ghost_random_count,
                ghost_random: (&parts.ghost_random).into(),
            },
            kick: KickView {
                base: parts.base_kicks,
                extra: parts.extra_kicks.count(),
                extra_level: parts.extra_kicks.level(),
                random_count: parts.kick_random_count,
                random: (&parts.kick_random).into(),
            },
            mixer: MixerView {
                drums: mix.drums,
                drums_on: mix.drums_on,
                metronome: mix.levels[Channel::Metronome.index()],
                hi_hat: channel(Channel::HiHat),
                snare: channel(Channel::Snare),
                kick: channel(Channel::Kick),
            },
            ticks_per_beat: parts.time.ticks_per_beat(),
            ticks_per_bar: parts.time.ticks_per_bar(),
            notation: notation(&self.pattern),
            limits: LIMITS,
        }
    }
}
