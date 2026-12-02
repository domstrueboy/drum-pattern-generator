//! The pattern's parts as the submenus set them. Each part keeps its own
//! seed, so making one part again leaves the others where they are - only
//! the parts placed around it may move.

use drum_patterns::{
    EXTRA_KICK_LEVELS, Feel, GHOST_LEVELS, HI_HAT_DENSITY, HiHatAccents, MAX_BARS, NoteValue,
    Pattern, TimeSignature, Variants, base_kicks, extra_kicks, ghost_notes, hi_hat_accents,
    hi_hat_pulse, hi_hat_random, snare,
};
use rand::rngs::StdRng;
use rand::{Rng, RngExt, SeedableRng};

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;

/// The most of any counted hit a bar: one on every 16th.
pub const MAX_COUNT: u8 = 16;

/// How many variants Random holds until the user picks another count.
pub const RANDOM_COUNT: u8 = 4;

/// Random's set: a seed, how many variants, and the one playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Set {
    pub(crate) seed: u64,
    pub(crate) count: u8,
    pub(crate) index: u8,
}

impl Set {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            count: RANDOM_COUNT,
            index: 0,
        }
    }

    /// How many variants the set holds.
    pub fn count(&self) -> u8 {
        self.count
    }

    /// The variant playing, from 0.
    pub fn index(&self) -> u8 {
        self.index
    }

    fn variants(&self) -> Variants {
        Variants::new(self.seed, self.count)
    }

    fn step(&mut self) {
        self.index = self.variants().next(self.index);
    }

    fn set_count(&mut self, count: u8) {
        self.count = Variants::new(self.seed, count).count();
        self.index = 0;
    }

    fn rng(&self) -> StdRng {
        self.variants().rng(self.index)
    }
}

/// The most variants Random remembers to step back through.
pub const HISTORY: usize = 32;

/// Random's variants heard, oldest first, each kept by its seed, and the
/// one playing: Random adds a fresh one, back and forward step through
/// them. Empty until Random is first pressed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct History {
    pub(crate) seeds: Vec<u64>,
    pub(crate) index: usize,
}

impl History {
    /// How many variants it holds.
    pub fn len(&self) -> usize {
        self.seeds.len()
    }

    /// Whether Random was never pressed.
    pub fn is_empty(&self) -> bool {
        self.seeds.is_empty()
    }

    /// The variant playing, from 0.
    pub fn index(&self) -> usize {
        self.index
    }

    /// A fresh variant, played now; past [`HISTORY`] the oldest goes.
    fn fresh(&mut self, seed: u64) {
        if self.seeds.len() == HISTORY {
            self.seeds.remove(0);
        }
        self.seeds.push(seed);
        self.index = self.seeds.len() - 1;
    }

    fn back(&mut self) {
        self.index = self.index.saturating_sub(1);
    }

    fn forward(&mut self) {
        self.index = (self.index + 1).min(self.len().saturating_sub(1));
    }

    /// The playing variant's random source; `None` while empty.
    fn rng(&self) -> Option<StdRng> {
        self.seeds
            .get(self.index)
            .map(|&s| StdRng::seed_from_u64(s))
    }
}

/// Generate's ladder: a count a bar, and a level each press raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ladder {
    pub(crate) count: u8,
    pub(crate) level: u8,
}

impl Ladder {
    fn new(count: u8) -> Self {
        Self { count, level: 1 }
    }

    /// Hits a bar.
    pub fn count(&self) -> u8 {
        self.count
    }

    /// The difficulty, from 1.
    pub fn level(&self) -> u8 {
        self.level
    }

    /// A new count starts the ladder again from the easiest level.
    fn set_count(&mut self, count: u8) {
        *self = Self::new(count.min(MAX_COUNT));
    }

    fn raise(&mut self, top: u8) {
        self.level = (self.level + 1).min(top);
    }
}

/// Every part's settings and seed. The same parts always build the same
/// pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parts {
    pub(crate) time: TimeSignature,
    pub(crate) bars: u8,
    pub(crate) pulse: NoteValue,
    pub(crate) hi_hat_random: bool,
    pub(crate) density: u8,
    pub(crate) hi_hat_accents: HiHatAccents,
    pub(crate) hi_hat_history: History,
    pub(crate) feel: Feel,
    pub(crate) accents: u8,
    pub(crate) snare_seed: u64,
    pub(crate) base_kicks: u8,
    pub(crate) base_kick_seed: u64,
    pub(crate) extra_kicks: Ladder,
    pub(crate) extra_kick_seed: u64,
    pub(crate) ghosts: Ladder,
    pub(crate) ghost_set: Set,
}

impl Parts {
    /// One bar of 4/4 - 8ths on the hi-hat accented on the beats, the
    /// basic snare, two kicks - with every seed drawn from `rng`.
    pub fn new(rng: &mut impl Rng) -> Self {
        Self {
            time: TimeSignature::FOUR_FOUR,
            bars: 1,
            pulse: NoteValue::Eighth,
            hi_hat_random: false,
            density: HI_HAT_DENSITY,
            hi_hat_accents: HiHatAccents::Beats,
            hi_hat_history: History::default(),
            feel: Feel::Basic,
            accents: 0,
            snare_seed: rng.random(),
            base_kicks: 2,
            base_kick_seed: rng.random(),
            extra_kicks: Ladder::new(0),
            extra_kick_seed: rng.random(),
            ghosts: Ladder::new(0),
            ghost_set: Set::new(rng.random()),
        }
    }

    /// The pattern's length, 1 to [`MAX_BARS`].
    pub fn set_bars(&mut self, bars: u8) {
        self.bars = bars.clamp(1, MAX_BARS);
    }

    /// A pulse plays in full: choosing one turns Random off.
    pub fn set_pulse(&mut self, pulse: NoteValue) {
        self.pulse = pulse;
        self.hi_hat_random = false;
    }

    /// The hi-hat's Random: a fresh variant, played at once - Random
    /// turns on if it was off.
    pub fn hi_hat_random(&mut self, rng: &mut impl Rng) {
        self.hi_hat_history.fresh(rng.random());
        self.hi_hat_random = true;
    }

    /// The variant heard before the one playing, Random on.
    pub fn hi_hat_random_back(&mut self) {
        self.hi_hat_history.back();
        self.hi_hat_random = !self.hi_hat_history.is_empty();
    }

    /// The variant heard after the one playing, Random on.
    pub fn hi_hat_random_forward(&mut self) {
        self.hi_hat_history.forward();
        self.hi_hat_random = !self.hi_hat_history.is_empty();
    }

    /// The share of Random's off-beat hits kept, in percent.
    pub fn set_density(&mut self, percent: u8) {
        self.density = percent.min(100);
    }

    /// The snare's main hits.
    pub fn set_feel(&mut self, feel: Feel) {
        self.feel = feel;
    }

    /// Accents a bar, placed afresh even when the count is the same - so
    /// choosing a count again is how to hear other accents.
    pub fn set_accents(&mut self, count: u8, rng: &mut impl Rng) {
        self.accents = count.min(MAX_COUNT);
        self.snare_seed = rng.random();
    }

    /// Ghost notes a bar, from the easiest level again.
    pub fn set_ghosts(&mut self, count: u8) {
        self.ghosts.set_count(count);
    }

    /// Generate: ghost notes a level harder, a new set of variants.
    pub fn generate_ghosts(&mut self, rng: &mut impl Rng) {
        self.ghosts.raise(GHOST_LEVELS);
        self.ghost_set = Set {
            count: self.ghost_set.count,
            ..Set::new(rng.random())
        };
    }

    /// The ghost notes' Random: the next variant at the same level.
    pub fn ghost_random(&mut self) {
        self.ghost_set.step();
    }

    /// How many variants the ghost notes' Random holds; back to the first.
    pub fn set_ghost_random_count(&mut self, count: u8) {
        self.ghost_set.set_count(count);
    }

    /// Base kicks a bar, where they were as far as the count allows.
    pub fn set_base_kicks(&mut self, count: u8) {
        self.base_kicks = count.min(MAX_COUNT);
    }

    /// Generate: the base kicks placed afresh.
    pub fn generate_base_kicks(&mut self, rng: &mut impl Rng) {
        self.base_kick_seed = rng.random();
    }

    /// Extra kicks a bar, from the easiest level again.
    pub fn set_extra_kicks(&mut self, count: u8) {
        self.extra_kicks.set_count(count);
    }

    /// Generate: extra kicks a level harder, placed afresh.
    pub fn generate_extra_kicks(&mut self, rng: &mut impl Rng) {
        self.extra_kicks.raise(EXTRA_KICK_LEVELS);
        self.extra_kick_seed = rng.random();
    }

    /// The pattern, built in the generator's order: snare, base kicks,
    /// extra kicks, ghost notes, hi-hat, each fitting around those before
    /// it.
    pub fn build(&self) -> Pattern {
        let seeded = StdRng::seed_from_u64;
        let mut pattern = Pattern::new(self.time, self.bars).expect("bars are kept in range");
        snare(
            &mut pattern,
            self.feel,
            self.accents,
            &mut seeded(self.snare_seed),
        );
        base_kicks(
            &mut pattern,
            self.base_kicks,
            &mut seeded(self.base_kick_seed),
        );
        extra_kicks(
            &mut pattern,
            self.extra_kicks.count,
            self.extra_kicks.level,
            &mut seeded(self.extra_kick_seed),
        );
        ghost_notes(
            &mut pattern,
            self.ghosts.count,
            self.ghosts.level,
            &mut self.ghost_set.rng(),
        );

        match self.hi_hat_history.rng() {
            Some(mut rng) if self.hi_hat_random => {
                hi_hat_random(&mut pattern, self.pulse, self.density, &mut rng);
            }
            _ => hi_hat_pulse(&mut pattern, self.pulse),
        }
        hi_hat_accents(&mut pattern, self.hi_hat_accents);
        pattern
    }
}
