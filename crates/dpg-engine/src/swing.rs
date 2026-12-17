//! Swing: the second note of each pair played later - the 8th between two
//! beats, the 16th between two 8ths - from halfway towards the end of its
//! pair. The notes between move in proportion; only the straight grid
//! moves, so triplets stay even (the author, 2026-12-11).

use drum_patterns::{NoteValue, TICKS_PER_QUARTER};

#[cfg(test)]
#[path = "swing_tests.rs"]
mod tests;

/// The second note of a pair played straight: halfway.
pub const STRAIGHT: f32 = 0.5;
/// Where a triplet puts it, two thirds through: the Swing button's place.
pub const TRIPLET: f32 = 2.0 / 3.0;
/// The furthest: three quarters through, on the pair's last 16th - the
/// Shuffle button's place.
pub const DOTTED: f32 = 0.75;

/// Where the second note of each pair plays, as a share of the pair: the
/// 8ths' within a quarter, the 16ths' within an 8th. Each is kept to
/// [`STRAIGHT`]..=[`DOTTED`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    eighths: f32,
    sixteenths: f32,
}

impl Default for Swing {
    /// Straight.
    fn default() -> Self {
        Self::new(STRAIGHT, STRAIGHT)
    }
}

impl Swing {
    /// The 8ths' place and the 16ths', each kept in range; not a number
    /// counts as straight.
    pub fn new(eighths: f32, sixteenths: f32) -> Self {
        let keep = |place: f32| {
            if place.is_nan() {
                STRAIGHT
            } else {
                place.clamp(STRAIGHT, DOTTED)
            }
        };
        Self {
            eighths: keep(eighths),
            sixteenths: keep(sixteenths),
        }
    }

    /// Where the 8th between two beats plays.
    pub fn eighths(&self) -> f32 {
        self.eighths
    }

    /// Where the 16th between two 8ths plays.
    pub fn sixteenths(&self) -> f32 {
        self.sixteenths
    }

    /// Whether nothing moves.
    pub fn is_straight(&self) -> bool {
        self.eighths == STRAIGHT && self.sixteenths == STRAIGHT
    }

    /// Whether a note on `tick` moves with the 8ths' slider: any 16th but
    /// the beat's own - the 16ths between move in proportion.
    pub fn moves_with_eighths(tick: u64) -> bool {
        let sixteenth = u64::from(NoteValue::Sixteenth.ticks());
        tick.is_multiple_of(sixteenth) && !tick.is_multiple_of(u64::from(TICKS_PER_QUARTER))
    }

    /// Whether a note on `tick` moves with the 16ths' slider: the 16th
    /// between two 8ths.
    pub fn moves_with_sixteenths(tick: u64) -> bool {
        let sixteenth = u64::from(NoteValue::Sixteenth.ticks());
        tick % (2 * sixteenth) == sixteenth
    }

    pub(crate) fn pack(self) -> u64 {
        (u64::from(self.eighths.to_bits()) << 32) | u64::from(self.sixteenths.to_bits())
    }

    pub(crate) fn unpack(bits: u64) -> Self {
        Self::new(
            f32::from_bits((bits >> 32) as u32),
            f32::from_bits(bits as u32),
        )
    }

    /// Where `tick` plays, in ticks. A tick off the 16ths' grid - a
    /// triplet's - plays where it is.
    pub(crate) fn played(&self, tick: u64) -> f64 {
        let sixteenth = u64::from(NoteValue::Sixteenth.ticks());
        if self.is_straight() || !tick.is_multiple_of(sixteenth) {
            return tick as f64;
        }
        let quarter = u64::from(TICKS_PER_QUARTER);
        let start = tick - tick % quarter;
        start as f64 + self.within_quarter((tick % quarter) as f64)
    }

    /// The straight position heard when `played` is: the playhead follows
    /// the swung notes, so a note lights as it sounds.
    pub(crate) fn heard(&self, played: f64) -> f64 {
        if self.is_straight() || !played.is_finite() {
            return played;
        }
        let quarter = f64::from(TICKS_PER_QUARTER);
        let start = (played / quarter).floor() * quarter;
        let eighth = quarter / 2.0;
        let x = unpair(played - start, quarter, self.eighths);
        let first = (x / eighth).floor() * eighth;
        start + first + unpair(x - first, eighth, self.sixteenths)
    }

    /// A position within a quarter, swung: the 16ths within their 8th,
    /// then the 8ths within the quarter, carrying the 16ths along.
    fn within_quarter(&self, x: f64) -> f64 {
        let quarter = f64::from(TICKS_PER_QUARTER);
        let eighth = quarter / 2.0;
        let first = (x / eighth).floor() * eighth;
        let x = first + pair(x - first, eighth, self.sixteenths);
        pair(x, quarter, self.eighths)
    }
}

/// `x` within a pair `len` long, its second half starting at `place`
/// instead of halfway: each half stretched or squeezed to fit.
fn pair(x: f64, len: f64, place: f32) -> f64 {
    let (half, second) = (len / 2.0, len * f64::from(place));
    if x < half {
        x * second / half
    } else {
        second + (x - half) * (len - second) / (len - half)
    }
}

/// [`pair`] undone.
fn unpair(x: f64, len: f64, place: f32) -> f64 {
    let (half, second) = (len / 2.0, len * f64::from(place));
    if x < second {
        x * half / second
    } else {
        half + (x - second) * (len - half) / (len - second)
    }
}
