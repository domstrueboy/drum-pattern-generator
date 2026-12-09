//! The pattern's parts as the submenus set them. Each part keeps its own
//! seed, so making one part again leaves the others where they are - only
//! the parts placed around it may move.

use drum_patterns::{
    EXTRA_KICK_LEVELS, Feel, GHOST_LEVELS, HI_HAT_DENSITY, HiHatAccents, MAX_BARS, NoteValue,
    Pattern, Pins, TimeSignature, base_kicks, extra_kicks, ghost_notes, ghost_notes_random,
    hi_hat_accents, hi_hat_pulse, hi_hat_random, kick_random, snare, snare_accents,
    snare_accents_random, snare_feel,
};
use rand::rngs::StdRng;
use rand::{Rng, RngExt, SeedableRng};
use serde::Deserialize;

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;

/// The most of any counted hit a bar: one on every 16th.
pub const MAX_COUNT: u8 = 16;

/// Ghost notes Random places over the whole pattern until the user picks
/// another count.
pub const GHOST_RANDOM_COUNT: u8 = 4;

/// Kicks Random adds to each bar's 1 over the whole pattern until the
/// user picks another count.
pub const KICK_RANDOM_COUNT: u8 = 4;

/// The most variants Random remembers to step back through.
pub const MAX_VARIANTS: usize = 32;

/// A part's Random: whether it plays, the variants heard - oldest first,
/// each kept by its seed - and the one playing. A press adds a fresh one;
/// back and forward step through them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Random {
    pub(crate) on: bool,
    pub(crate) seeds: Vec<u64>,
    pub(crate) index: usize,
}

impl Random {
    /// Whether Random plays rather than the part's other rule.
    pub fn on(&self) -> bool {
        self.on
    }

    /// How many variants it holds.
    pub fn len(&self) -> usize {
        self.seeds.len()
    }

    /// Whether it was never pressed.
    pub fn is_empty(&self) -> bool {
        self.seeds.is_empty()
    }

    /// The variant playing, from 0.
    pub fn index(&self) -> usize {
        self.index
    }

    /// Steps as the buttons ask: a fresh variant from `rng`, past
    /// [`MAX_VARIANTS`] the oldest going, or one back or on. It plays at once.
    fn step(&mut self, step: RandomStep, rng: &mut impl Rng) {
        match step {
            RandomStep::Fresh => {
                if self.seeds.len() == MAX_VARIANTS {
                    self.seeds.remove(0);
                }
                self.seeds.push(rng.random());
                self.index = self.seeds.len() - 1;
            }
            RandomStep::Back => self.index = self.index.saturating_sub(1),
            RandomStep::Forward => self.index = (self.index + 1).min(self.len().saturating_sub(1)),
        }
        self.on = !self.is_empty();
    }

    /// The playing variant's random source; `None` while off.
    fn rng(&self) -> Option<StdRng> {
        let seed = self.seeds.get(self.index).filter(|_| self.on)?;
        Some(StdRng::seed_from_u64(*seed))
    }
}

/// A part with a Random.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum RandomPart {
    /// Hi-hats on the pulse's grid.
    HiHat,
    /// Snare accents, each bar its own.
    Accents,
    /// Ghost notes, a count for the whole pattern.
    Ghosts,
    /// Kicks: each bar's 1 and a count for the whole pattern.
    Kicks,
}

/// A press of Random's buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum RandomStep {
    /// Random itself: a fresh variant.
    Fresh,
    /// ◀: the variant heard before.
    Back,
    /// ▶: the variant heard after.
    Forward,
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
    pub(crate) density: u8,
    pub(crate) hi_hat_accents: HiHatAccents,
    pub(crate) hi_hat_random: Random,
    pub(crate) feel: Feel,
    pub(crate) accents: u8,
    pub(crate) snare_seed: u64,
    pub(crate) accent_random: Random,
    pub(crate) base_kicks: u8,
    pub(crate) base_kick_seed: u64,
    pub(crate) extra_kicks: Ladder,
    pub(crate) extra_kick_seed: u64,
    pub(crate) ghosts: Ladder,
    pub(crate) ghost_seed: u64,
    pub(crate) ghost_random_count: u8,
    pub(crate) ghost_random: Random,
    pub(crate) kick_random_count: u8,
    pub(crate) kick_random: Random,
}

impl Parts {
    /// One bar of 4/4 - 8ths on the hi-hat accented on the beats, the
    /// basic snare, two kicks - with every seed drawn from `rng`.
    pub fn new(rng: &mut impl Rng) -> Self {
        Self {
            time: TimeSignature::FOUR_FOUR,
            bars: 1,
            pulse: NoteValue::Eighth,
            density: HI_HAT_DENSITY,
            hi_hat_accents: HiHatAccents::Beats,
            hi_hat_random: Random::default(),
            feel: Feel::Basic,
            accents: 0,
            snare_seed: rng.random(),
            accent_random: Random::default(),
            base_kicks: 2,
            base_kick_seed: rng.random(),
            extra_kicks: Ladder::new(0),
            extra_kick_seed: rng.random(),
            ghosts: Ladder::new(0),
            ghost_seed: rng.random(),
            ghost_random_count: GHOST_RANDOM_COUNT,
            ghost_random: Random::default(),
            kick_random_count: KICK_RANDOM_COUNT,
            kick_random: Random::default(),
        }
    }

    /// The pattern's length, 1 to [`MAX_BARS`].
    pub fn set_bars(&mut self, bars: u8) {
        self.bars = bars.clamp(1, MAX_BARS);
    }

    /// A pulse plays in full: choosing one turns Random off.
    pub fn set_pulse(&mut self, pulse: NoteValue) {
        self.pulse = pulse;
        self.hi_hat_random.on = false;
    }

    /// A press of a part's Random buttons.
    pub fn random(&mut self, part: RandomPart, step: RandomStep, rng: &mut impl Rng) {
        let random = match part {
            RandomPart::HiHat => &mut self.hi_hat_random,
            RandomPart::Accents => &mut self.accent_random,
            RandomPart::Ghosts => &mut self.ghost_random,
            RandomPart::Kicks => &mut self.kick_random,
        };
        random.step(step, rng);
    }

    /// The share of Random's off-beat hits kept, in percent.
    pub fn set_density(&mut self, percent: u8) {
        self.density = percent.min(100);
    }

    /// Where the hi-hat's hits are accented.
    pub fn set_hi_hat_accents(&mut self, accents: HiHatAccents) {
        self.hi_hat_accents = accents;
    }

    /// Where the snare's main hits go; nothing else moves.
    pub fn set_feel(&mut self, feel: Feel) {
        self.feel = feel;
    }

    /// Accents a bar, where they were as far as the count allows - by
    /// Generate's rule or Random's, whichever plays.
    pub fn set_accents(&mut self, count: u8) {
        self.accents = count.min(MAX_COUNT);
    }

    /// Generate: one bar's accents placed afresh, repeated in every bar;
    /// Random off.
    pub fn generate_accents(&mut self, rng: &mut impl Rng) {
        self.snare_seed = rng.random();
        self.accent_random.on = false;
    }

    /// Ghost notes a bar, from the easiest level again; Random off.
    pub fn set_ghosts(&mut self, count: u8) {
        self.ghosts.set_count(count);
        self.ghost_random.on = false;
    }

    /// Generate: one bar's ghost notes a level harder, placed afresh and
    /// repeated in every bar; Random off.
    pub fn generate_ghosts(&mut self, rng: &mut impl Rng) {
        self.ghosts.raise(GHOST_LEVELS);
        self.ghost_seed = rng.random();
        self.ghost_random.on = false;
    }

    /// Ghost notes Random spreads over the whole pattern, 1 to
    /// [`MAX_COUNT`].
    pub fn set_ghost_random_count(&mut self, count: u8) {
        self.ghost_random_count = count.clamp(1, MAX_COUNT);
    }

    /// Base kicks a bar, where they were as far as the count allows.
    pub fn set_base_kicks(&mut self, count: u8) {
        self.base_kicks = count.min(MAX_COUNT);
        self.kick_random.on = false;
    }

    /// Generate: the base kicks placed afresh.
    pub fn generate_base_kicks(&mut self, rng: &mut impl Rng) {
        self.base_kick_seed = rng.random();
        self.kick_random.on = false;
    }

    /// Extra kicks a bar, from the easiest level again.
    pub fn set_extra_kicks(&mut self, count: u8) {
        self.extra_kicks.set_count(count);
        self.kick_random.on = false;
    }

    /// Generate: extra kicks a level harder, placed afresh.
    pub fn generate_extra_kicks(&mut self, rng: &mut impl Rng) {
        self.extra_kicks.raise(EXTRA_KICK_LEVELS);
        self.extra_kick_seed = rng.random();
        self.kick_random.on = false;
    }

    /// How many kicks Random adds to each bar's 1, over the whole
    /// pattern.
    pub fn set_kick_random_count(&mut self, count: u8) {
        self.kick_random_count = count.clamp(1, MAX_COUNT);
    }

    /// The pattern, built in the generator's order: snare and its
    /// accents, base kicks, extra kicks, ghost notes, each fitting around
    /// those before it; then the feel moves the snare's main hits, and the
    /// hi-hat goes on top. Where a part's Random is on, its variant
    /// plays instead of the part's other rule.
    pub fn build(&self) -> Pattern {
        let seeded = StdRng::seed_from_u64;
        // Pins come in step 14b.
        let none = &Pins::NONE;
        let mut pattern = Pattern::new(self.time, self.bars).expect("bars are kept in range");
        snare(&mut pattern);
        match self.accent_random.rng() {
            Some(mut rng) => {
                snare_accents_random(&mut pattern, self.accents, none, &mut rng);
            }
            None => snare_accents(
                &mut pattern,
                self.accents,
                none,
                &mut seeded(self.snare_seed),
            ),
        }
        match self.kick_random.rng() {
            Some(mut rng) => kick_random(&mut pattern, self.kick_random_count, none, &mut rng),
            None => {
                let base = &mut seeded(self.base_kick_seed);
                base_kicks(&mut pattern, self.base_kicks, none, base);
                let (count, level) = (self.extra_kicks.count, self.extra_kicks.level);
                extra_kicks(
                    &mut pattern,
                    count,
                    level,
                    none,
                    &mut seeded(self.extra_kick_seed),
                );
            }
        }
        let level = self.ghosts.level;
        match self.ghost_random.rng() {
            Some(mut rng) => {
                ghost_notes_random(&mut pattern, self.ghost_random_count, level, none, &mut rng);
            }
            None => {
                let count = self.ghosts.count;
                ghost_notes(
                    &mut pattern,
                    count,
                    level,
                    none,
                    &mut seeded(self.ghost_seed),
                );
            }
        }
        snare_feel(&mut pattern, self.feel);
        match self.hi_hat_random.rng() {
            Some(mut rng) => hi_hat_random(&mut pattern, self.pulse, self.density, &mut rng),
            None => hi_hat_pulse(&mut pattern, self.pulse),
        }
        hi_hat_accents(&mut pattern, self.hi_hat_accents);
        pattern
    }
}
