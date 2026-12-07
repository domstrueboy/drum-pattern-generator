use super::*;
use crate::dsp::peak;

const RATE: u32 = 48_000;

fn crossings(samples: &[f32]) -> usize {
    samples
        .windows(2)
        .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
        .count()
}

#[test]
fn every_sound_peaks_at_full_scale_and_dies_away() {
    for sound in ClickSound::ALL {
        for high in [true, false] {
            let samples = click_sample(sound, RATE, high);
            assert!((peak(&samples) - 1.0).abs() < 1e-4, "{sound:?} {high}");
            let last_ms = &samples[samples.len() - 48..];
            assert!(peak(last_ms) < 0.02, "{sound:?} {high} rings to the end");
        }
    }
}

#[test]
fn every_bar_click_is_higher() {
    for sound in ClickSound::ALL {
        let high = click_sample(sound, RATE, true);
        let low = click_sample(sound, RATE, false);
        assert_eq!(high.len(), low.len(), "{sound:?}");
        assert!(
            crossings(&high) * 10 > crossings(&low) * 11,
            "{sound:?}: {} vs {}",
            crossings(&high),
            crossings(&low)
        );
    }
}

#[test]
fn the_sounds_differ() {
    for (i, a) in ClickSound::ALL.iter().enumerate() {
        for b in &ClickSound::ALL[i + 1..] {
            assert_ne!(
                click_sample(*a, RATE, false),
                click_sample(*b, RATE, false),
                "{a:?} and {b:?}"
            );
        }
    }
}

#[test]
fn the_button_steps_through_all_six_and_round() {
    let mut sound = ClickSound::default();
    let mut seen = vec![sound];
    for _ in 1..ClickSound::ALL.len() {
        sound = sound.next();
        seen.push(sound);
    }
    assert_eq!(seen, ClickSound::ALL);
    assert_eq!(sound.next(), ClickSound::Click);
}

#[test]
fn the_electronic_beep_is_bright_and_short() {
    let beep = click_sample(ClickSound::Electronic, RATE, false);
    let click = click_sample(ClickSound::Click, RATE, false);
    assert!(beep.len() < click.len() * 2);
    // It holds at full level where the plain click has died away.
    let at_20ms = |s: &[f32]| peak(&s[960..1008]);
    assert!(at_20ms(&beep) > 0.5);
    assert!(at_20ms(&click) < 0.1);
}
