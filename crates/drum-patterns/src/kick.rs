//! The kick part. Base kicks sit on the grid's 8ths the snare leaves free;
//! extra kicks sit on the 16ths between, harder with each Generate - on
//! the triplet grid, 8th and 16th triplets:
//!
//! | Level | Allowed |
//! |---|---|
//! | 1 | the `a` before a beat, not next to an accent |
//! | 2 | any weak 16th, not next to an accent |
//! | 3 | next to accents too |
//!
//! Random replaces both: each bar's 1, and a count for the whole pattern
//! on any free 16th. A kick never shares a tick with a snare hit of any
//! kind - unless it is pinned there.

use rand::Rng;
use rand::seq::IndexedRandom;

use crate::ladder;
use crate::pattern::{Hit, HitKind, Instrument, Pattern};
use crate::pins::Pins;
use crate::spread::spread;

#[cfg(test)]
#[path = "kick_tests.rs"]
mod tests;

/// Rewrites the base kicks: `count` kicks a bar on 8ths that have no
/// snare hit of any kind - the first always on the 1, the rest at random.
/// Each bar gets its own. Asking for more than the free 8ths places one on
/// each. `pins` (on the 8ths) change their own bar's count. Kicks between
/// the 8ths - the extra kicks - and other instruments are left alone.
pub fn base_kicks(pattern: &mut Pattern, count: u8, pins: &Pins, rng: &mut impl Rng) {
    let per_bar = pattern.time().ticks_per_bar();
    let eighth = pattern.grid().eighth();
    let on_eighth = move |tick: u32| (tick % per_bar).is_multiple_of(eighth);
    pattern.retain(|h| h.instrument != Instrument::Kick || !on_eighth(h.tick));

    for bar in 0..pattern.bars() as u32 {
        let start = bar * per_bar;
        let ticks = start..start + per_bar;
        let free: Vec<u32> = ticks
            .clone()
            .step_by(eighth as usize)
            .filter(|&t| pattern.get(t, Instrument::Snare).is_none() && !pins.holds(t))
            .collect();
        let (one, rest): (Vec<u32>, Vec<u32>) = free.iter().partition(|&&t| t == start);
        let placed = (count as usize).saturating_sub(pins.off_in(ticks.clone()));
        let others = placed.saturating_sub(one.len());
        let chosen: Vec<u32> = one
            .into_iter()
            .take(placed)
            .chain(rest.sample(rng, others).copied())
            .chain(pins.on_in(ticks))
            .collect();
        set_kicks(pattern, chosen);
    }
}

/// The hardest extra-kick level; higher levels count as this one.
pub const EXTRA_KICK_LEVELS: u8 = 3;

/// Rewrites the extra kicks: `count` a bar on the 16ths between the 8ths,
/// at difficulty `level` (1 to [`EXTRA_KICK_LEVELS`]; 0 counts as 1),
/// never on a snare hit of any kind. Each bar gets its own; `pins`
/// (between the 8ths) change their own bar's count. Base kicks and other
/// instruments are left alone.
pub fn extra_kicks(pattern: &mut Pattern, count: u8, level: u8, pins: &Pins, rng: &mut impl Rng) {
    let time = pattern.time();
    let per_bar = time.ticks_per_bar();
    let per_beat = time.ticks_per_beat();
    let sixteenth = pattern.grid().sixteenth();
    let weak = move |tick: u32| !(tick % per_bar).is_multiple_of(2 * sixteenth);
    pattern.retain(|h| h.instrument != Instrument::Kick || !weak(h.tick));

    let level = level.clamp(1, EXTRA_KICK_LEVELS);
    let near = ladder::Neighbours::new(pattern);
    let snare: Vec<u32> = pattern.hits_of(Instrument::Snare).map(|h| h.tick).collect();
    let accents: Vec<u32> = pattern
        .hits_of(Instrument::Snare)
        .filter(|h| h.kind == HitKind::Accent)
        .map(|h| h.tick)
        .collect();

    let allowed_at = |level: u8, tick: u32| {
        let before_beat = (tick % per_bar) % per_beat == per_beat - sixteenth;
        match level {
            1 => before_beat && !near.any(tick, &accents),
            2 => !near.any(tick, &accents),
            _ => true,
        }
    };

    for bar in 0..pattern.bars() as u32 {
        let start = bar * per_bar;
        let ticks = start..start + per_bar;
        let free: Vec<u32> = ticks
            .clone()
            .step_by(sixteenth as usize)
            .filter(|&t| weak(t) && !snare.contains(&t) && !pins.holds(t))
            .collect();
        let at = |level: u8| -> Vec<u32> {
            free.iter()
                .copied()
                .filter(|&t| allowed_at(level, t))
                .collect()
        };
        let easier = if level > 1 { at(level - 1) } else { Vec::new() };
        let placed = (count as usize).saturating_sub(pins.off_in(ticks.clone()));
        let mut chosen = ladder::pick(&easier, &at(level), placed, rng);
        chosen.extend(pins.on_in(ticks));
        set_kicks(pattern, chosen);
    }
}

/// Random's kicks, in place of base and extra kicks: the 1 of every bar,
/// as base kicks keep it, and `count` more for the whole pattern on any
/// 16th without a snare hit - spread over the bars as evenly as it goes
/// (the bars with one more chosen at random), each bar placed on its own.
/// `pins` count from the pattern's start: one tapped in adds to the
/// count, one tapped away takes from it - but a bar's 1 tapped away only
/// leaves that bar without its 1. Other instruments are left alone.
pub fn kick_random(pattern: &mut Pattern, count: u8, pins: &Pins, rng: &mut impl Rng) {
    pattern.retain(|h| h.instrument != Instrument::Kick);
    let per_bar = pattern.time().ticks_per_bar();
    let bars = pattern.bars() as u32;
    let ones_off = (0..bars)
        .filter(|bar| pins.off().contains(&(bar * per_bar)))
        .count();
    let off = pins.off_in(0..pattern.len_ticks()) - ones_off;
    let placed = u8::try_from((count as usize).saturating_sub(off)).expect("at most count");
    let shares = spread(placed, bars, rng);
    for (bar, &n) in (0..bars).zip(&shares) {
        let start = bar * per_bar;
        let ticks = start..start + per_bar;
        let free: Vec<u32> = ticks
            .clone()
            .step_by(pattern.grid().sixteenth() as usize)
            .filter(|&t| pattern.get(t, Instrument::Snare).is_none() && !pins.holds(t))
            .collect();
        let (one, rest): (Vec<u32>, Vec<u32>) = free.iter().partition(|&&t| t == start);
        let chosen: Vec<u32> = one
            .into_iter()
            .chain(rest.sample(rng, n).copied())
            .chain(pins.on_in(ticks))
            .collect();
        set_kicks(pattern, chosen);
    }
}

fn set_kicks(pattern: &mut Pattern, ticks: impl IntoIterator<Item = u32>) {
    for tick in ticks {
        let hit = Hit::new(tick, Instrument::Kick, HitKind::Normal);
        pattern.set(hit).expect("every tick is inside the pattern");
    }
}
