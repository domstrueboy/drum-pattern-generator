//! The snare part: the main hits on 2 and 4, then accents on the grid's
//! 8ths on top -
//! one bar's repeated (Generate), or each bar's own (Random). Ghost notes
//! are in `ghost_notes`. Every part is placed against 2 and 4; the feel
//! moves the main hits last, so half and double time move only the snare.

use rand::Rng;
use rand::seq::IndexedRandom;

use crate::pattern::{Hit, HitKind, Instrument, Pattern};
use crate::pins::Pins;
use crate::time::Grid;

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
    /// Every "и" - 2 and 4 counted at double speed, four a bar; on the
    /// triplet grid, the third of each three.
    DoubleTime,
}

impl Feel {
    /// The main hits' ticks within one bar of `beats` beats of
    /// `per_beat` ticks on `grid`.
    fn ticks_in_bar(self, beats: u32, per_beat: u32, grid: Grid) -> Vec<u32> {
        match self {
            Self::Basic => (1..beats).step_by(2).map(|b| b * per_beat).collect(),
            Self::HalfTime => vec![beats / 2 * per_beat],
            Self::DoubleTime => (0..beats)
                .map(|b| b * per_beat + grid.and(per_beat))
                .collect(),
        }
    }
}

/// Rewrites the snare as the basic feel's main hits in every bar; accents,
/// kicks and ghost notes are placed against them, and [`snare_feel`] moves
/// them last. Other instruments are left alone.
pub fn snare(pattern: &mut Pattern) {
    pattern.clear(Instrument::Snare);
    for tick in main_hits(pattern, Feel::Basic) {
        set(pattern, tick, HitKind::Normal);
    }
}

/// Moves the main hits to `feel`'s, once every other part is placed - so
/// the kicks, hi-hats, accents and ghost notes stay where the basic feel
/// put them. The moved snare wins over what it lands on: a kick there
/// goes, a ghost note becomes the main hit; an accent stays, the louder
/// of the two. Basic leaves the pattern as it is.
pub fn snare_feel(pattern: &mut Pattern, feel: Feel) {
    pattern.retain(|h| h.instrument != Instrument::Snare || h.kind != HitKind::Normal);
    for tick in main_hits(pattern, feel) {
        pattern.remove(tick, Instrument::Kick);
        let accented = pattern
            .get(tick, Instrument::Snare)
            .is_some_and(|h| h.kind == HitKind::Accent);
        if !accented {
            set(pattern, tick, HitKind::Normal);
        }
    }
}

/// The ticks of `feel`'s main hits over the whole pattern.
fn main_hits(pattern: &Pattern, feel: Feel) -> Vec<u32> {
    let time = pattern.time();
    let per_bar = time.ticks_per_bar();
    let in_bar = feel.ticks_in_bar(time.beats() as u32, time.ticks_per_beat(), pattern.grid());
    (0..pattern.bars() as u32)
        .flat_map(|bar| in_bar.iter().map(move |&t| bar * per_bar + t))
        .collect()
}

/// Generate's accents: `count` accented snare hits placed once and
/// repeated in every bar, on the grid's 8ths free in each - never on the 1, which is
/// the kick's, a main hit or a kick already written. Asking for more than
/// the free 8ths places one on each. `pins` count within one bar and
/// repeat like the rest. Main hits, ghost notes and other instruments are
/// left alone.
pub fn snare_accents(pattern: &mut Pattern, count: u8, pins: &Pins, rng: &mut impl Rng) {
    clear_accents(pattern);
    let per_bar = pattern.time().ticks_per_bar();
    let bars = pattern.bars() as u32;
    let everywhere: Vec<u32> = free_eighths(pattern, 0)
        .into_iter()
        .filter(|&t| (1..bars).all(|bar| is_free(pattern, bar * per_bar + t)))
        .filter(|&t| !pins.holds(t))
        .collect();
    let placed = (count as usize).saturating_sub(pins.off_in(0..per_bar));
    let chosen: Vec<u32> = everywhere
        .sample(rng, placed)
        .copied()
        .chain(pins.on_in(0..per_bar))
        .collect();
    for bar in 0..bars {
        for &tick in &chosen {
            set(pattern, bar * per_bar + tick, HitKind::Accent);
        }
    }
}

/// Random's accents: as [`snare_accents`], but each bar gets its own - a
/// 1-bar pattern repeats them - and `pins` count from the pattern's
/// start.
pub fn snare_accents_random(pattern: &mut Pattern, count: u8, pins: &Pins, rng: &mut impl Rng) {
    clear_accents(pattern);
    let per_bar = pattern.time().ticks_per_bar();
    for bar in 0..pattern.bars() as u32 {
        let ticks = bar * per_bar..(bar + 1) * per_bar;
        let free: Vec<u32> = free_eighths(pattern, bar)
            .into_iter()
            .map(|t| bar * per_bar + t)
            .filter(|&t| !pins.holds(t))
            .collect();
        let placed = (count as usize).saturating_sub(pins.off_in(ticks.clone()));
        let chosen: Vec<u32> = free
            .sample(rng, placed)
            .copied()
            .chain(pins.on_in(ticks))
            .collect();
        for tick in chosen {
            set(pattern, tick, HitKind::Accent);
        }
    }
}

fn clear_accents(pattern: &mut Pattern) {
    pattern.retain(|h| h.instrument != Instrument::Snare || h.kind != HitKind::Accent);
}

/// The grid's 8ths of `bar`, from its start, an accent may take.
fn free_eighths(pattern: &Pattern, bar: u32) -> Vec<u32> {
    let per_bar = pattern.time().ticks_per_bar();
    let eighth = pattern.grid().eighth();
    (eighth..per_bar)
        .step_by(eighth as usize)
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
