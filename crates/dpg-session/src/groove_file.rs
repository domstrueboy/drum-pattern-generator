//! A groove as a file: the hits exactly as they play, every menu choice
//! behind them, and how it's played - bars, Bar skip, the crash, the
//! tempo. The hits are kept, not just the seeds: a later `rand` may draw
//! differently, and the groove must come back as it was. An older
//! version is brought up to this one as it's read.

use dpg_engine::{BPM_MAX, BPM_MIN, BarSkip, DOTTED, STRAIGHT, Swing};
use drum_patterns::{EXTRA_KICK_LEVELS, GHOST_LEVELS, Hit, MAX_BARS, Pattern, TimeSignature};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::names::{CrashName, FeelName, HiHatAccentsName, InstrumentName, KindName, PulseName};
use crate::parts::{Ladder, MAX_COUNT, MAX_VARIANTS, Parts, Random};
use crate::taps::{Edit, Tapped, Taps};

#[cfg(test)]
#[path = "groove_file_tests.rs"]
mod tests;

/// The format this build writes. It reads version 1 too.
pub const GROOVE_VERSION: u32 = 2;

/// A whole groove, as JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrooveFile {
    /// [`GROOVE_VERSION`] when written.
    pub version: u32,
    /// Beats per minute.
    pub bpm: f64,
    /// Bar skip's bars heard and silent, when on.
    pub bar_skip: Option<(u8, u8)>,
    /// Where the crash plays.
    pub crash: CrashName,
    /// Where the second note of each pair plays; left out while straight.
    #[serde(default, skip_serializing_if = "SwingFile::is_straight")]
    pub swing: SwingFile,
    /// The menus' choices and seeds.
    pub parts: PartsFile,
    /// The pattern's hits.
    pub hits: Vec<HitFile>,
}

/// The swing: the second note of each pair, as a share of the pair.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SwingFile {
    /// The 8th between two beats.
    pub eighths: f32,
    /// The 16th between two 8ths.
    pub sixteenths: f32,
}

impl Default for SwingFile {
    /// Straight.
    fn default() -> Self {
        Self {
            eighths: STRAIGHT,
            sixteenths: STRAIGHT,
        }
    }
}

impl SwingFile {
    /// Whether nothing moves.
    pub fn is_straight(&self) -> bool {
        *self == Self::default()
    }
}

/// One hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitFile {
    /// Ticks from the first bar's start.
    pub tick: u32,
    /// What is hit.
    pub instrument: InstrumentName,
    /// How hard.
    pub kind: KindName,
}

/// [`Parts`], every field, as plain data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartsFile {
    /// Beats a bar and the beat's note, `[4, 4]` for 4/4.
    pub time: (u8, u8),
    /// Bars in the pattern.
    pub bars: u8,
    /// The hi-hat's pulse.
    pub pulse: PulseName,
    /// Whether the hi-hat is Random's rather than the full pulse.
    pub hi_hat_random: bool,
    /// Random's density, in percent.
    pub density: u8,
    /// Where the hi-hat is accented.
    pub hi_hat_accents: HiHatAccentsName,
    /// The hi-hat Random's variants heard and the one playing.
    pub hi_hat_variants: RandomFile,
    /// The snare's time feel.
    pub feel: FeelName,
    /// Snare accents a bar.
    pub accents: u8,
    /// Where the accents fall.
    pub snare_seed: u64,
    /// Base kicks a bar.
    pub base_kicks: u8,
    /// Where the base kicks fall.
    pub base_kick_seed: u64,
    /// Extra kicks: count and level.
    pub extra_kicks: (u8, u8),
    /// Where the extra kicks fall.
    pub extra_kick_seed: u64,
    /// Ghost notes: count and level.
    pub ghosts: (u8, u8),
    /// Whether the accents are Random's rather than Generate's.
    #[serde(default)]
    pub accent_random: bool,
    /// The accents Random's variants heard and the one playing.
    #[serde(default)]
    pub accent_variants: RandomFile,
    /// Where Generate's ghost notes fall.
    #[serde(default)]
    pub ghost_seed: u64,
    /// Ghost notes Random spreads over the whole pattern.
    #[serde(default = "ghost_random_count")]
    pub ghost_random_count: u8,
    /// Whether the ghost notes are Random's rather than Generate's.
    #[serde(default)]
    pub ghost_random: bool,
    /// The ghost notes Random's variants heard and the one playing.
    #[serde(default)]
    pub ghost_variants: RandomFile,
    /// Kicks Random adds to each bar's 1 over the whole pattern.
    #[serde(default = "kick_random_count")]
    pub kick_random_count: u8,
    /// Whether the kicks are Random's rather than base and extra kicks.
    #[serde(default)]
    pub kick_random: bool,
    /// The kicks Random's variants heard and the one playing.
    #[serde(default)]
    pub kick_variants: RandomFile,
    /// The notes set by hand; left out while there are none.
    #[serde(default, skip_serializing_if = "TapsFile::is_empty")]
    pub taps: TapsFile,
}

/// The notes set by hand: each counted part's pins, once tapped, and the
/// edits where no count follows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TapsFile {
    /// The snare accents'.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accents: Option<TappedFile>,
    /// The ghost notes'.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghosts: Option<TappedFile>,
    /// The base kicks'.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_kicks: Option<TappedFile>,
    /// The extra kicks'.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_kicks: Option<TappedFile>,
    /// Kick Random's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kicks: Option<TappedFile>,
    /// Hits set or taken away where no count follows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<EditFile>,
}

impl TapsFile {
    /// Whether nothing was set by hand.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A part's pins.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TappedFile {
    /// The notes, in the order they were pinned.
    pub on: Vec<u32>,
    /// Places kept empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub off: Vec<u32>,
}

/// A hit set or taken away by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditFile {
    /// Ticks from the first bar's start.
    pub tick: u32,
    /// What is hit.
    pub instrument: InstrumentName,
    /// How hard; `null` takes the hit away.
    pub kind: Option<KindName>,
}

fn ghost_random_count() -> u8 {
    crate::parts::GHOST_RANDOM_COUNT
}

fn kick_random_count() -> u8 {
    crate::parts::KICK_RANDOM_COUNT
}

/// Random's variants heard, oldest first, and the one playing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RandomFile {
    /// Each variant's seed.
    pub seeds: Vec<u64>,
    /// The one playing, from 0.
    pub index: usize,
}

/// Why a file isn't a groove this build can open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrooveError {
    /// Not JSON of the right shape.
    Unreadable(String),
    /// Written by another version.
    Version(u32),
    /// A value out of range: which one.
    Invalid(&'static str),
}

impl std::fmt::Display for GrooveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable(why) => write!(f, "not a groove file: {why}"),
            Self::Version(v) => write!(f, "a groove file of version {v}, newer than this app"),
            Self::Invalid(what) => write!(f, "a groove file with a bad {what}"),
        }
    }
}

impl std::error::Error for GrooveError {}

impl GrooveFile {
    /// As pretty JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a groove always serializes")
    }

    /// Read from JSON of this version or an older one; checked when
    /// opened.
    pub fn from_json(json: &str) -> Result<Self, GrooveError> {
        let mut value: Value = serde_json::from_str(json).map_err(unreadable)?;
        upgrade(&mut value)?;
        serde_json::from_value(value).map_err(unreadable)
    }

    /// The parts and the pattern it holds, every value checked.
    pub(crate) fn unpack(&self) -> Result<Opened, GrooveError> {
        use GrooveError::Invalid;
        if !(BPM_MIN..=BPM_MAX).contains(&self.bpm) {
            return Err(Invalid("tempo"));
        }
        let bar_skip = match self.bar_skip {
            None => None,
            Some((play, skip)) => Some(BarSkip::new(play, skip).ok_or(Invalid("bar skip"))?),
        };
        let in_range = |place: f32| (STRAIGHT..=DOTTED).contains(&place);
        let SwingFile {
            eighths,
            sixteenths,
        } = self.swing;
        if !in_range(eighths) || !in_range(sixteenths) {
            return Err(Invalid("swing"));
        }
        let parts = self.parts.unpack()?;
        let mut pattern = Pattern::new(parts.time, parts.bars)
            .map_err(|_| Invalid("bars"))?
            .with_grid(parts.grid());
        for h in &self.hits {
            pattern
                .set(Hit {
                    tick: h.tick,
                    instrument: h.instrument.into(),
                    kind: h.kind.into(),
                })
                .map_err(|_| Invalid("hit"))?;
        }
        Ok(Opened {
            bpm: self.bpm,
            bar_skip,
            crash: self.crash,
            swing: Swing::new(eighths, sixteenths),
            parts,
            pattern,
        })
    }
}

fn unreadable(e: serde_json::Error) -> GrooveError {
    GrooveError::Unreadable(e.to_string())
}

/// Brings a groove's JSON of an older version up to this one, in place.
pub(crate) fn upgrade(json: &mut Value) -> Result<(), GrooveError> {
    match json.get("version").and_then(Value::as_u64) {
        Some(1) => upgrade_v1(json),
        Some(v) if v == u64::from(GROOVE_VERSION) => Ok(()),
        Some(v) => Err(GrooveError::Version(v.try_into().unwrap_or(u32::MAX))),
        None => Err(GrooveError::Unreadable("no version".into())),
    }
}

/// Version 1 kept a lap for each time through a dotted pulse, and the
/// hi-hat's Random as a set of variants. Version 2 keeps the first lap -
/// what a dotted pulse plays now that it starts over each loop - and the
/// set's variants as the ones heard, at their exact seeds, the one
/// playing still playing.
fn upgrade_v1(json: &mut Value) -> Result<(), GrooveError> {
    use GrooveError::Invalid;
    let shape = || GrooveError::Unreadable("not a version 1 groove".into());
    let file = json.as_object_mut().ok_or_else(shape)?;
    let laps = file.remove("laps").ok_or_else(shape)?;
    let first = laps.get(0).cloned().ok_or(Invalid("laps"))?;
    file.insert("hits".into(), first);
    let parts = file
        .get_mut("parts")
        .and_then(Value::as_object_mut)
        .ok_or_else(shape)?;
    let set = parts.remove("hiHatSet").ok_or_else(shape)?;
    let (seed, count, index): (u64, u8, u8) = serde_json::from_value(set).map_err(unreadable)?;
    if !(1..=V1_MAX_VARIANTS).contains(&count) || index >= count {
        return Err(Invalid("hi-hat variants"));
    }
    let seeds: Vec<u64> = (0..count).map(|i| v1_seed(seed, i)).collect();
    parts.insert(
        "hiHatVariants".into(),
        json!({ "seeds": seeds, "index": index }),
    );
    file.insert("version".into(), GROOVE_VERSION.into());
    Ok(())
}

/// The most variants a version 1 set held.
const V1_MAX_VARIANTS: u8 = 24;

/// The seed version 1 drew variant `index` of a set from. Frozen: a
/// change would bring old files back with other hi-hats.
fn v1_seed(seed: u64, index: u8) -> u64 {
    const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;
    seed ^ (u64::from(index) + 1).wrapping_mul(GOLDEN)
}

/// A groove opened: what the session takes from it.
#[derive(Debug)]
pub(crate) struct Opened {
    pub bpm: f64,
    pub bar_skip: Option<BarSkip>,
    pub crash: CrashName,
    pub swing: Swing,
    pub parts: Parts,
    pub pattern: Pattern,
}

/// The groove playing, as a file.
pub(crate) fn pack(
    bpm: f64,
    bar_skip: Option<BarSkip>,
    crash: CrashName,
    swing: Swing,
    parts: &Parts,
    pattern: &Pattern,
) -> GrooveFile {
    GrooveFile {
        version: GROOVE_VERSION,
        bpm,
        bar_skip: bar_skip.map(|s| (s.play(), s.skip())),
        crash,
        swing: SwingFile {
            eighths: swing.eighths(),
            sixteenths: swing.sixteenths(),
        },
        parts: PartsFile::pack(parts),
        hits: pattern
            .hits()
            .iter()
            .map(|h| HitFile {
                tick: h.tick,
                instrument: h.instrument.into(),
                kind: h.kind.into(),
            })
            .collect(),
    }
}

impl PartsFile {
    fn pack(p: &Parts) -> Self {
        let history = |r: &Random| RandomFile {
            seeds: r.seeds.clone(),
            index: r.index,
        };
        let ladder = |l: &Ladder| (l.count, l.level);
        Self {
            time: (p.time.beats(), p.time.unit()),
            bars: p.bars,
            pulse: p.pulse.into(),
            hi_hat_random: p.hi_hat_random.on,
            density: p.density,
            hi_hat_accents: p.hi_hat_accents.into(),
            hi_hat_variants: history(&p.hi_hat_random),
            feel: p.feel.into(),
            accents: p.accents,
            snare_seed: p.snare_seed,
            base_kicks: p.base_kicks,
            base_kick_seed: p.base_kick_seed,
            extra_kicks: ladder(&p.extra_kicks),
            extra_kick_seed: p.extra_kick_seed,
            ghosts: ladder(&p.ghosts),
            accent_random: p.accent_random.on,
            accent_variants: history(&p.accent_random),
            ghost_seed: p.ghost_seed,
            ghost_random_count: p.ghost_random_count,
            ghost_random: p.ghost_random.on,
            ghost_variants: history(&p.ghost_random),
            kick_random_count: p.kick_random_count,
            kick_random: p.kick_random.on,
            kick_variants: history(&p.kick_random),
            taps: TapsFile::pack(&p.taps),
        }
    }

    fn unpack(&self) -> Result<Parts, GrooveError> {
        use GrooveError::Invalid;
        // Heard variants with one playing, or none heard and Random off.
        let random = |on: bool, RandomFile { seeds, index }: &RandomFile, what| {
            let heard = !seeds.is_empty() && *index < seeds.len();
            let unheard = seeds.is_empty() && *index == 0 && !on;
            if seeds.len() > MAX_VARIANTS || !(heard || unheard) {
                return Err(Invalid(what));
            }
            Ok(Random {
                on,
                seeds: seeds.clone(),
                index: *index,
            })
        };
        let ladder = |(count, level): (u8, u8), top, what| {
            if count > MAX_COUNT || !(1..=top).contains(&level) {
                return Err(Invalid(what));
            }
            Ok(Ladder { count, level })
        };
        let count = |n: u8, what| {
            if n > MAX_COUNT {
                Err(Invalid(what))
            } else {
                Ok(n)
            }
        };
        let time = TimeSignature::new(self.time.0, self.time.1).ok_or(Invalid("time"))?;
        if !(1..=MAX_BARS).contains(&self.bars) {
            return Err(Invalid("bars"));
        }
        if self.density > 100 {
            return Err(Invalid("density"));
        }
        // A part pinned by hand keeps its count at zero.
        let lowest = |tapped: &Option<TappedFile>| u8::from(tapped.is_none());
        if !(lowest(&self.taps.ghosts)..=MAX_COUNT).contains(&self.ghost_random_count) {
            return Err(Invalid("ghost notes Random count"));
        }
        if !(lowest(&self.taps.kicks)..=MAX_COUNT).contains(&self.kick_random_count) {
            return Err(Invalid("kicks Random count"));
        }
        let taps = self
            .taps
            .unpack(time.ticks_per_bar() * u32::from(self.bars))?;
        Ok(Parts {
            time,
            bars: self.bars,
            pulse: self.pulse.into(),
            hi_hat_random: random(self.hi_hat_random, &self.hi_hat_variants, "hi-hat variants")?,
            density: self.density,
            hi_hat_accents: self.hi_hat_accents.into(),
            feel: self.feel.into(),
            accents: count(self.accents, "accents")?,
            snare_seed: self.snare_seed,
            base_kicks: count(self.base_kicks, "base kicks")?,
            base_kick_seed: self.base_kick_seed,
            extra_kicks: ladder(self.extra_kicks, EXTRA_KICK_LEVELS, "extra kicks")?,
            extra_kick_seed: self.extra_kick_seed,
            ghosts: ladder(self.ghosts, GHOST_LEVELS, "ghost notes")?,
            accent_random: random(self.accent_random, &self.accent_variants, "accent variants")?,
            ghost_seed: self.ghost_seed,
            ghost_random_count: self.ghost_random_count,
            ghost_random: random(self.ghost_random, &self.ghost_variants, "ghost variants")?,
            kick_random_count: self.kick_random_count,
            kick_random: random(self.kick_random, &self.kick_variants, "kick variants")?,
            taps,
        })
    }
}

impl TapsFile {
    fn pack(taps: &Taps) -> Self {
        let tapped = |t: &Option<Tapped>| {
            t.as_ref().map(|t| TappedFile {
                on: t.on.clone(),
                off: t.off.clone(),
            })
        };
        Self {
            accents: tapped(&taps.accents),
            ghosts: tapped(&taps.ghosts),
            base_kicks: tapped(&taps.base_kicks),
            extra_kicks: tapped(&taps.extra_kicks),
            kicks: tapped(&taps.kicks),
            edits: taps
                .edits
                .iter()
                .map(|e| EditFile {
                    tick: e.tick,
                    instrument: e.instrument.into(),
                    kind: e.kind.map(Into::into),
                })
                .collect(),
        }
    }

    /// Every tick checked against the pattern's length, `len`.
    fn unpack(&self, len: u32) -> Result<Taps, GrooveError> {
        let invalid = GrooveError::Invalid("notes set by hand");
        let tapped = |t: &Option<TappedFile>| match t {
            None => Ok(None),
            Some(t) if t.on.iter().chain(&t.off).all(|&tick| tick < len) => Ok(Some(Tapped {
                on: t.on.clone(),
                off: t.off.clone(),
            })),
            Some(_) => Err(invalid.clone()),
        };
        let edits = self
            .edits
            .iter()
            .map(|e| match e.instrument {
                InstrumentName::Crash => Err(invalid.clone()),
                _ if e.tick >= len => Err(invalid.clone()),
                instrument => Ok(Edit {
                    tick: e.tick,
                    instrument: instrument.into(),
                    kind: e.kind.map(Into::into),
                }),
            })
            .collect::<Result<_, _>>()?;
        Ok(Taps {
            accents: tapped(&self.accents)?,
            ghosts: tapped(&self.ghosts)?,
            base_kicks: tapped(&self.base_kicks)?,
            extra_kicks: tapped(&self.extra_kicks)?,
            kicks: tapped(&self.kicks)?,
            edits,
        })
    }
}
