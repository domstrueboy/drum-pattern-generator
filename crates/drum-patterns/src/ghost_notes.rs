//! Ghost notes: quiet snare hits on the grid's 16ths, simple at first and
//! harder with each Generate - one bar's repeated - or a count for the
//! whole pattern from Random.
//!
//! | Level | Allowed |
//! |---|---|
//! | 1 | weak 16ths, not next to an accent, not on a kick |
//! | 2 | weak 16ths, next to accents too |
//! | 3 | any free 16th, 8ths too; still not on a kick |
//! | 4 | any free 16th, on a kick too |

use rand::Rng;

use crate::ladder;
use crate::pattern::{Hit, HitKind, Instrument, Pattern};
use crate::pins::Pins;
use crate::spread::spread;

#[cfg(test)]
#[path = "ghost_notes_tests.rs"]
mod tests;

/// The hardest ghost-note level; higher levels count as this one.
pub const GHOST_LEVELS: u8 = 4;

/// Generate's ghost notes: `count` a bar at difficulty `level` (1 to
/// [`GHOST_LEVELS`]; 0 counts as 1), placed once and repeated in every
/// bar, on 16ths the level allows in each - never on another snare hit.
/// `pins` count within one bar and repeat like the rest. Main hits,
/// accents and other instruments are left alone.
pub fn ghost_notes(pattern: &mut Pattern, count: u8, level: u8, pins: &Pins, rng: &mut impl Rng) {
    let rules = Rules::new(pattern, level);
    let (per_bar, bars) = (rules.per_bar, pattern.bars() as u32);
    let everywhere = |level: u8| -> Vec<u32> {
        (0..per_bar)
            .step_by(rules.sixteenth as usize)
            .filter(|&t| !pins.holds(t))
            .filter(|&t| (0..bars).all(|bar| rules.allows(level, bar * per_bar + t)))
            .collect()
    };
    let placed = (count as usize).saturating_sub(pins.off_in(0..per_bar));
    let mut chosen = rules.pick(everywhere, placed, rng);
    chosen.extend(pins.on_in(0..per_bar));
    for bar in 0..bars {
        for &tick in &chosen {
            set(pattern, bar * per_bar + tick);
        }
    }
}

/// Random's ghost notes: `count` for the whole pattern, spread evenly
/// over its bars - the bars that get one more chosen at random - each
/// bar placed on its own, at difficulty `level` as [`ghost_notes`].
/// `pins` count from the pattern's start, adding to the count or taking
/// from it.
pub fn ghost_notes_random(
    pattern: &mut Pattern,
    count: u8,
    level: u8,
    pins: &Pins,
    rng: &mut impl Rng,
) {
    let rules = Rules::new(pattern, level);
    let (per_bar, bars) = (rules.per_bar, pattern.bars() as u32);
    let off = pins.off_in(0..pattern.len_ticks());
    let placed = u8::try_from((count as usize).saturating_sub(off)).expect("at most count");
    let shares = spread(placed, bars, rng);
    for (bar, &n) in (0..bars).zip(&shares) {
        let start = bar * per_bar;
        let in_bar = |level: u8| -> Vec<u32> {
            (start..start + per_bar)
                .step_by(rules.sixteenth as usize)
                .filter(|&t| rules.allows(level, t) && !pins.holds(t))
                .collect()
        };
        let mut chosen = rules.pick(in_bar, n, rng);
        chosen.extend(pins.on_in(start..start + per_bar));
        for tick in chosen {
            set(pattern, tick);
        }
    }
}

/// Where the ladder lets a ghost note go, read from the pattern once its
/// old ghost notes are gone.
struct Rules {
    level: u8,
    per_bar: u32,
    sixteenth: u32,
    near: ladder::Neighbours,
    snare: Vec<u32>,
    accents: Vec<u32>,
    kicks: Vec<u32>,
}

impl Rules {
    fn new(pattern: &mut Pattern, level: u8) -> Self {
        pattern.retain(|h| h.instrument != Instrument::Snare || h.kind != HitKind::Ghost);
        let snare = |accents_only: bool| -> Vec<u32> {
            pattern
                .hits_of(Instrument::Snare)
                .filter(|h| !accents_only || h.kind == HitKind::Accent)
                .map(|h| h.tick)
                .collect()
        };
        Self {
            level: level.clamp(1, GHOST_LEVELS),
            per_bar: pattern.time().ticks_per_bar(),
            sixteenth: pattern.grid().sixteenth(),
            near: ladder::Neighbours::new(pattern),
            snare: snare(false),
            accents: snare(true),
            kicks: pattern.hits_of(Instrument::Kick).map(|h| h.tick).collect(),
        }
    }

    /// Whether `level` lets a ghost note go at `tick`.
    fn allows(&self, level: u8, tick: u32) -> bool {
        let weak = !(tick % self.per_bar).is_multiple_of(2 * self.sixteenth);
        let on_kick = self.kicks.contains(&tick);
        !self.snare.contains(&tick)
            && match level {
                1 => weak && !self.near.any(tick, &self.accents) && !on_kick,
                2 => weak && !on_kick,
                3 => !on_kick,
                _ => true,
            }
    }

    /// `count` of the ticks `at` gives for this level, at least one of
    /// them new to it (see [`ladder::pick`]).
    fn pick(&self, at: impl Fn(u8) -> Vec<u32>, count: usize, rng: &mut impl Rng) -> Vec<u32> {
        let easier = if self.level > 1 {
            at(self.level - 1)
        } else {
            Vec::new()
        };
        ladder::pick(&easier, &at(self.level), count, rng)
    }
}

fn set(pattern: &mut Pattern, tick: u32) {
    let hit = Hit::new(tick, Instrument::Snare, HitKind::Ghost);
    pattern.set(hit).expect("every tick is inside the pattern");
}
