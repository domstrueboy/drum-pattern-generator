use super::*;

const RATE: u32 = 48_000;

#[test]
fn subdivisions_play_quieter() {
    let clicks = Clicks::new(RATE);
    for sound in ClickSound::ALL {
        let (_, beat) = clicks.sound(sound, Click::Beat);
        let (_, between) = clicks.sound(sound, Click::Between);
        assert!((20.0 * (between / beat).log10() - SUBDIVISION_DB).abs() < 1e-4);
    }
}

#[test]
fn sounds_survive_an_atomic() {
    for sound in ClickSound::ALL {
        assert_eq!(click_sound_from_u8(click_sound_to_u8(sound)), sound);
    }
}

#[test]
fn each_sound_holds_its_bar_and_beat_samples() {
    let clicks = Clicks::new(RATE);
    for sound in ClickSound::ALL {
        assert_eq!(
            clicks.sound(sound, Click::Bar).0,
            click_sample(sound, RATE, true)
        );
        assert_eq!(
            clicks.sound(sound, Click::Beat).0,
            click_sample(sound, RATE, false)
        );
    }
}
