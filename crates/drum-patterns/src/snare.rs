//! The snare part: the feel's main hits, then accents on 8ths on top -
//! one bar's repeated (Generate), or each bar's own (Random). Ghost notes
//! are in `ghost_notes`.

use rand::Rng;
use rand::seq::IndexedRandom;

use crate::pattern::{Hit, HitKind, Instrument, Pattern};
use crate::time::NoteValue;

#[cfg(test)]
#[path = "snare_tests.rs"]
mod tests;

/// Where the snare's main hits sit. Written for 4/4; in other time
/// signatures each takes the same shape over the bar's beats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Feel {
    /// The backbeat: beats 2 and 4 - every even beat.
    #[default]
    Basic,
    /// Beat 3 only - the beat halfway through the bar.
    HalfTime,
    /// Every "и" - 2 and 4 counted at double speed, four a bar.
    DoubleTime,
}

impl Feel {
    /// The main hits' ticks within one bar of `beats` beats of
    /// `per_beat` ticks.
    fn ticks_in_bar(self, beats: u32, per_beat: u32) -> Vec<u32> {
        match self {
            Self::Basic => (1..beats).step_by(2).map(|b| b * per_beat).collect(),
            Self::HalfTime => vec![beats / 2 * per_beat],
            Self::DoubleTime => (0..beats).map(|b| b * per_beat + per_beat / 2).collect(),
        }
    }
}

/// Rewrites the snare as the feel's main hits in every bar; accents and
/// ghost notes come on top. Other instruments are left alone.
pub fn snare(pattern: &mut Pattern, feel: Feel) {
    pattern.clear(Instrument::Snare);
    let time = pattern.time();
    let per_bar = time.ticks_per_bar();
    let main = feel.ticks_in_bar(time.beats() as u32, time.ticks_per_beat());
    for bar in 0..pattern.bars() as u32 {
        for &tick in &main {
            set(pattern, bar * per_bar + tick, HitKind::Normal);
        }
    }
}

/// Generate's accents: `count` accented snare hits placed once and
/// repeated in every bar, on 8ths free in each - never on the 1, which is
/// the kick's, a main hit or a kick already written. Asking for more than
/// the free 8ths places one on each. Main hits, ghost notes and other
/// instruments are left alone.
pub fn snare_accents(pattern: &mut Pattern, count: u8, rng: &mut impl Rng) {
    clear_accents(pattern);
    let per_bar = pattern.time().ticks_per_bar();
    let bars = pattern.bars() as u32;
    let everywhere: Vec<u32> = free_eighths(pattern, 0)
        .into_iter()
        .filter(|&t| (1..bars).all(|bar| is_free(pattern, bar * per_bar + t)))
        .collect();
    let chosen: Vec<u32> = everywhere.sample(rng, count as usize).copied().collect();
    for bar in 0..bars {
        for &tick in &chosen {
            set(pattern, bar * per_bar + tick, HitKind::Accent);
        }
    }
}

/// Random's accents: as [`snare_accents`], but each bar gets its own - a
/// 1-bar pattern repeats them.
pub fn snare_accents_random(pattern: &mut Pattern, count: u8, rng: &mut impl Rng) {
    clear_accents(pattern);
    let per_bar = pattern.time().ticks_per_bar();
    for bar in 0..pattern.bars() as u32 {
        let free: Vec<u32> = free_eighths(pattern, bar)
            .into_iter()
            .map(|t| bar * per_bar + t)
            .collect();
        for &tick in free.sample(rng, count as usize) {
            set(pattern, tick, HitKind::Accent);
        }
    }
}

fn clear_accents(pattern: &mut Pattern) {
    pattern.retain(|h| h.instrument != Instrument::Snare || h.kind != HitKind::Accent);
}

/// The 8ths of `bar`, from its start, an accent may take.
fn free_eighths(pattern: &Pattern, bar: u32) -> Vec<u32> {
    let per_bar = pattern.time().ticks_per_bar();
    (NoteValue::Eighth.ticks()..per_bar)
        .step_by(NoteValue::Eighth.ticks() as usize)
        .filter(|&t| is_free(pattern, bar * per_bar + t))
        .collect()
}

fn is_free(pattern: &Pattern, tick: u32) -> bool {
    pattern.get(tick, Instrument::Snare).is_none() && pattern.get(tick, Instrument::Kick).is_none()
}

fn set(pattern: &mut Pattern, tick: u32, kind: HitKind) {
    let hit = Hit::new(tick, Instrument::Snare, kind);
    pattern.set(hit).expect("every tick is inside the pattern");
}
