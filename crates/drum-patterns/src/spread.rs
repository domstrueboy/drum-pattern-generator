//! A count for the whole pattern, shared out over its bars as evenly as
//! it goes: Random's ghost notes and kicks feel like one phrase, not one
//! bar crowded and the next empty.

use rand::Rng;
use rand::seq::IndexedRandom;

#[cfg(test)]
#[path = "spread_tests.rs"]
mod tests;

/// How many of `count` each of `bars` bars gets: the same in each, and
/// one more in as many bars as are left over, chosen at random.
pub(crate) fn spread(count: u8, bars: u32, rng: &mut impl Rng) -> Vec<usize> {
    let (count, bars) = (u32::from(count), bars.max(1));
    let all: Vec<u32> = (0..bars).collect();
    let more: Vec<u32> = all.sample(rng, (count % bars) as usize).copied().collect();
    (0..bars)
        .map(|bar| (count / bars + u32::from(more.contains(&bar))) as usize)
        .collect()
}
