//! A groove: every setting that shapes a pattern, plus one seed, built
//! into a whole pattern in one go. The looper asks for grooves this way;
//! the app builds its first pattern so, then regenerates parts by hand.

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::ghost_notes::ghost_notes;
use crate::hi_hat::{HiHatAccents, hi_hat_accents, hi_hat_pulse, hi_hat_random};
use crate::kick::{base_kicks, extra_kicks};
use crate::pattern::{Pattern, PatternError};
use crate::pins::Pins;
use crate::snare::{Feel, snare, snare_accents, snare_feel};
use crate::time::{Grid, NoteValue, TimeSignature};

#[cfg(test)]
#[path = "groove_tests.rs"]
mod tests;

/// The settings of a groove. The same groove always builds the same
/// pattern - with the same version of `rand`, whose generator may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Groove {
    /// The time signature.
    pub time: TimeSignature,
    /// The pattern's length, 1 to [`crate::MAX_BARS`].
    pub bars: u8,
    /// The hi-hat pulse.
    pub hi_hat: NoteValue,
    /// `None` plays the whole pulse; `Some(density)` plays Random at that
    /// density (see [`hi_hat_random`]).
    pub hi_hat_random: Option<u8>,
    /// Which hi-hat hits are accented.
    pub hi_hat_accents: HiHatAccents,
    /// The snare's main hits.
    pub feel: Feel,
    /// Snare accents a bar, the same in every bar.
    pub accents: u8,
    /// Ghost notes a bar, the same in every bar.
    pub ghosts: u8,
    /// The ghost notes' difficulty, 1 to [`crate::GHOST_LEVELS`].
    pub ghost_level: u8,
    /// Base kicks a bar, on the 8ths.
    pub base_kicks: u8,
    /// Extra kicks a bar, on the 16ths between.
    pub extra_kicks: u8,
    /// The extra kicks' difficulty, 1 to [`crate::EXTRA_KICK_LEVELS`].
    pub extra_kick_level: u8,
    /// Decides every random choice; a new seed is a new groove.
    pub seed: u64,
}

impl Default for Groove {
    /// One bar of 4/4: 8ths on the hi-hat, the basic snare, two kicks.
    fn default() -> Self {
        Self {
            time: TimeSignature::FOUR_FOUR,
            bars: 1,
            hi_hat: NoteValue::Eighth,
            hi_hat_random: None,
            hi_hat_accents: HiHatAccents::Off,
            feel: Feel::Basic,
            accents: 0,
            ghosts: 0,
            ghost_level: 1,
            base_kicks: 2,
            extra_kicks: 0,
            extra_kick_level: 1,
            seed: 0,
        }
    }
}

impl Groove {
    /// Builds the pattern on the grid its pulse sets: snare, base kicks,
    /// extra kicks, ghost notes, each part fitting around those before it;
    /// then the feel moves the snare's main hits, and the hi-hat goes on
    /// top. Each part draws from its own seed, so a part's count only
    /// moves the parts that avoid it.
    pub fn build(&self) -> Result<Pattern, PatternError> {
        let mut pattern = Pattern::new(self.time, self.bars)?.with_grid(Grid::of(self.hi_hat));
        let rng = |part: u64| StdRng::seed_from_u64(mix(self.seed, part));

        snare(&mut pattern);
        snare_accents(&mut pattern, self.accents, &Pins::NONE, &mut rng(0));
        base_kicks(&mut pattern, self.base_kicks, &Pins::NONE, &mut rng(1));
        extra_kicks(
            &mut pattern,
            self.extra_kicks,
            self.extra_kick_level,
            &Pins::NONE,
            &mut rng(2),
        );
        ghost_notes(
            &mut pattern,
            self.ghosts,
            self.ghost_level,
            &Pins::NONE,
            &mut rng(3),
        );
        snare_feel(&mut pattern, self.feel);
        match self.hi_hat_random {
            None => hi_hat_pulse(&mut pattern, self.hi_hat),
            Some(density) => hi_hat_random(&mut pattern, self.hi_hat, density, &mut rng(4)),
        }
        hi_hat_accents(&mut pattern, self.hi_hat_accents);
        Ok(pattern)
    }
}

/// Seed number `n` drawn from `seed`: the same pair always gives the same
/// seed, and nearby `n` give seeds far apart.
fn mix(seed: u64, n: u64) -> u64 {
    const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;
    seed ^ (n + 1).wrapping_mul(GOLDEN)
}
