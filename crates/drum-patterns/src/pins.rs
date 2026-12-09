//! Pins: a part's notes tapped in or away by hand. A generator keeps them
//! and places the rest of its count around them, so the part's settings
//! still say what plays: a pin tapped in adds one to its bar, one tapped
//! away takes one.

use std::ops::Range;

#[cfg(test)]
#[path = "pins_tests.rs"]
mod tests;

/// One part's pins, as ticks. A part repeated in every bar (Generate's
/// accents and ghost notes) counts them within one bar and repeats them;
/// every other part counts them from the pattern's start. Pins past the
/// end are left out, so a pattern made shorter keeps working.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Pins {
    on: Vec<u32>,
    off: Vec<u32>,
}

impl Pins {
    /// No pins: the part as the generator alone places it.
    pub const NONE: Self = Self {
        on: Vec::new(),
        off: Vec::new(),
    };

    /// Notes tapped in (`on`) and places tapped empty (`off`). A tick in
    /// both stays a note.
    pub fn new(on: impl IntoIterator<Item = u32>, off: impl IntoIterator<Item = u32>) -> Self {
        let mut on: Vec<u32> = on.into_iter().collect();
        on.sort_unstable();
        on.dedup();
        let mut off: Vec<u32> = off.into_iter().filter(|t| !on.contains(t)).collect();
        off.sort_unstable();
        off.dedup();
        Self { on, off }
    }

    /// The notes tapped in, in tick order.
    pub fn on(&self) -> &[u32] {
        &self.on
    }

    /// The places tapped empty, in tick order.
    pub fn off(&self) -> &[u32] {
        &self.off
    }

    /// Whether nothing is pinned.
    pub fn is_empty(&self) -> bool {
        self.on.is_empty() && self.off.is_empty()
    }

    /// Whether the generator must leave `tick` to the pins.
    pub(crate) fn holds(&self, tick: u32) -> bool {
        self.on.contains(&tick) || self.off.contains(&tick)
    }

    /// The notes tapped in within `ticks`.
    pub(crate) fn on_in(&self, ticks: Range<u32>) -> impl Iterator<Item = u32> + '_ {
        self.on.iter().copied().filter(move |t| ticks.contains(t))
    }

    /// How many places within `ticks` were tapped empty.
    pub(crate) fn off_in(&self, ticks: Range<u32>) -> usize {
        self.off.iter().filter(|t| ticks.contains(t)).count()
    }
}
