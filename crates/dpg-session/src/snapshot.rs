//! What the screen shows, sent whole after every command. Names follow
//! the UI's (camelCase), values the spec's menus.

use dpg_engine::{Channel, Swing, click_at};
use drum_patterns::{Grid, Instrument};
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
use crate::settings::{Corners, Language, Rotation, Theme, View};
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
    /// The kit playing, as the Sound menu chose it.
    pub kit: KitView,
    /// The user's saved kits, listed after the presets.
    pub kits: Vec<KitEntry>,
    /// The kit playing's files - a preset's edits, or a saved kit's.
    pub files: FilesView,
    /// The presets with edits, marked in the Sound menu.
    pub edited_presets: Vec<PresetName>,
    /// Why the last kit command failed, until the next command.
    pub kit_error: Option<KitError>,
    /// The user's saved grooves, oldest first.
    pub grooves: Vec<GrooveEntry>,
    /// Why the last Grooves menu command failed, until the next command.
    pub grooves_error: Option<GroovesError>,
    /// The saved groove open, if one is.
    pub open_groove: Option<OpenGrooveView>,
    /// The pattern's length in bars.
    pub bars: u8,
    /// Stacked or scrolled bars.
    pub view: View,
    /// Settings' theme.
    pub theme: Theme,
    /// Settings' corners.
    pub corners: Corners,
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
    /// Where the second note of each pair plays.
    pub swing: SwingView,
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
    /// Ticks between the places a note may be set by hand: a 16th, or a
    /// 16th triplet on the triplet grid.
    pub note_step: u32,
    /// The pattern spelled as notation, ready to draw.
    pub notation: Notation,
    /// How far the menus' counts and levels go.
    pub limits: Limits,
}

/// The saved groove last opened or saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct OpenGrooveView {
    /// The groove, as the list has it.
    pub id: u32,
    /// Whether the groove playing differs from it as saved.
    pub changed: bool,
}

/// The swing sliders: where the second note of each pair plays, as a
/// share of the pair - 0.5 straight.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct SwingView {
    /// The 8th between two beats.
    pub eighths: f32,
    /// The 16th between two 8ths.
    pub sixteenths: f32,
    /// Whether the groove or the metronome has a note the 8ths' slider
    /// would move: a caption says so if not.
    pub eighths_move: bool,
    /// Whether it has one the 16ths' slider would move.
    pub sixteenths_move: bool,
}

/// The menus' ranges, so the UI never keeps its own copy.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct Limits {
    /// Most ghost notes, accents or kicks a bar.
    pub count: u8,
    /// Ghost notes' top level.
    pub ghost_levels: u8,
    /// Extra kicks' top level.
    pub extra_kick_levels: u8,
    /// A swing slider's start: straight.
    pub swing_straight: f32,
    /// Where Swing puts it: the triplet.
    pub swing_triplet: f32,
    /// Its end, where Shuffle puts it: the last 16th.
    pub swing_dotted: f32,
}

/// The ranges `dpg-session` and `drum-patterns` keep to.
pub const LIMITS: Limits = Limits {
    count: crate::parts::MAX_COUNT,
    ghost_levels: drum_patterns::GHOST_LEVELS,
    extra_kick_levels: drum_patterns::EXTRA_KICK_LEVELS,
    swing_straight: dpg_engine::STRAIGHT,
    swing_triplet: dpg_engine::TRIPLET,
    swing_dotted: dpg_engine::DOTTED,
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
    /// Whether notes were set by hand: the hi-hat is marked.
    pub edited: bool,
}

/// A count a bar, as a menu shows it: the lowest and the highest bar's,
/// the same unless notes set by hand made the bars differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct BarCount {
    /// The lowest bar's.
    pub low: u8,
    /// The highest bar's: what - and + count from.
    pub high: u8,
}

impl From<(u8, u8)> for BarCount {
    fn from((low, high): (u8, u8)) -> Self {
        Self { low, high }
    }
}

/// The Snare submenu's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct SnareView {
    /// The time feel.
    pub feel: FeelName,
    /// Accents a bar.
    pub accents: BarCount,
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
    /// Whether notes were set by hand outside the counts - on the main
    /// hits' places, say: the snare is marked.
    pub edited: bool,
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
    pub base: BarCount,
    /// Extra kicks a bar.
    pub extra: BarCount,
    /// The extra kicks' level, from 1.
    pub extra_level: u8,
    /// Kicks Random adds to each bar's 1 over the whole pattern.
    pub random_count: u8,
    /// Random, playing instead of base and extra kicks while on.
    pub random: RandomView,
    /// Whether notes were set by hand outside the counts: the kick is
    /// marked.
    pub edited: bool,
}

/// The faders, solos and mutes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct MixerView {
    /// The Drums toggle by Start.
    pub drums_on: bool,
    /// The Metronome fader, 0 to 1.
    pub metronome: f32,
    /// The crash's fader, 0 to 1: a level, no S or M.
    pub crash: f32,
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

/// The kit playing's files, as the Sound menu lists them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct FilesView {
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

/// One instrument's files, by the names they were picked under.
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
    /// The sliders, and whether each has a note to move: a hit of the
    /// pattern, or a click while the metronome is on - none on the
    /// triplet grid, which plays even.
    fn swing_view(&self) -> SwingView {
        let swing = self.remote.swing();
        let straight = self.pattern.grid() == Grid::Straight;
        let time = self.pattern.time();
        let hits = self.pattern.hits().iter().map(|h| u64::from(h.tick));
        let clicks = (0..u64::from(time.ticks_per_bar()))
            .filter(|&t| click_at(t, time, self.remote.subdivision()).is_some());
        let clicks = clicks.filter(|_| self.remote.metronome());
        let (mut eighths_move, mut sixteenths_move) = (false, false);
        for tick in hits.chain(clicks) {
            eighths_move |= Swing::moves_with_eighths(tick);
            sixteenths_move |= Swing::moves_with_sixteenths(tick);
        }
        SwingView {
            eighths: swing.eighths(),
            sixteenths: swing.sixteenths(),
            eighths_move: eighths_move && straight,
            sixteenths_move: sixteenths_move && straight,
        }
    }

    /// What the screen shows now.
    pub fn snapshot(&self) -> Snapshot {
        let remote = &self.remote;
        let parts = &self.parts;
        let counts = parts.menu_counts();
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
            files: {
                let kit = &self.choice.kit;
                let samples = |i: Instrument| kit.samples(i).into();
                FilesView {
                    fill: kit.fill.into(),
                    hi_hat: samples(Instrument::HiHat),
                    snare: samples(Instrument::Snare),
                    kick: samples(Instrument::Kick),
                    crash: samples(Instrument::Crash),
                }
            },
            edited_presets: self.edited.iter().map(|&p| p.into()).collect(),
            kit_error: self.kit_error.clone(),
            grooves: self.groove_list.clone(),
            grooves_error: self.grooves_error.clone(),
            open_groove: self.open_view(),
            bars: parts.bars,
            view: self.view,
            theme: self.theme,
            corners: self.corners,
            screen_off: self.screen_off,
            language: self.language,
            rotation_lock: self.rotation_lock,
            bar_skip: remote.bar_skip().map(|s| BarSkipView {
                play: s.play(),
                skip: s.skip(),
            }),
            crash: remote.crash().into(),
            swing: self.swing_view(),
            hi_hat: HiHatView {
                pulse: parts.pulse.into(),
                random: (&parts.hi_hat_random).into(),
                density: parts.density,
                accents: parts.hi_hat_accents.into(),
                edited: parts.edited(Instrument::HiHat),
            },
            snare: SnareView {
                feel: parts.feel.into(),
                accents: counts.accents.into(),
                ghosts: counts.ghosts,
                ghost_level: parts.ghosts.level(),
                accent_random: (&parts.accent_random).into(),
                ghost_random_count: counts.ghost_random,
                ghost_random: (&parts.ghost_random).into(),
                edited: parts.edited(Instrument::Snare),
            },
            kick: KickView {
                base: counts.base_kicks.into(),
                extra: counts.extra_kicks.into(),
                extra_level: parts.extra_kicks.level(),
                random_count: counts.kick_random,
                random: (&parts.kick_random).into(),
                edited: parts.edited(Instrument::Kick),
            },
            mixer: MixerView {
                drums_on: mix.drums_on,
                metronome: mix.levels[Channel::Metronome.index()],
                crash: mix.levels[Channel::Crash.index()],
                hi_hat: channel(Channel::HiHat),
                snare: channel(Channel::Snare),
                kick: channel(Channel::Kick),
            },
            ticks_per_beat: parts.time.ticks_per_beat(),
            ticks_per_bar: parts.time.ticks_per_bar(),
            note_step: parts.grid().sixteenth(),
            notation: notation(&self.pattern),
            limits: LIMITS,
        }
    }
}
