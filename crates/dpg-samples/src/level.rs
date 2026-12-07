//! Bringing samples up to full scale together, with one gain, so a ghost
//! sample stays as much quieter than the normal one as it was recorded -
//! and a kit's instruments keep their balance.

use crate::decode::Audio;
use crate::dsp::peak;

#[cfg(test)]
#[path = "level_tests.rs"]
mod tests;

/// Scales `sounds` - an instrument's samples, or a kit's - by one gain,
/// so the loudest peak lands at full scale. All silence is left as it is.
pub(crate) fn level<'a>(sounds: impl IntoIterator<Item = &'a mut Audio>) {
    let mut sounds: Vec<&mut Audio> = sounds.into_iter().collect();
    let peak = sounds.iter().map(|a| peak(&a.samples)).fold(0.0, f32::max);
    if peak == 0.0 {
        return;
    }
    let gain = 1.0 / peak;
    for sound in &mut sounds {
        sound.samples.iter_mut().for_each(|s| *s *= gain);
    }
}
