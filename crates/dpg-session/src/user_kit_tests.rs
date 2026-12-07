use super::*;
use crate::test_util::{sample, studio_kit as kit, wav_at};

#[test]
fn an_instrument_without_a_file_plays_the_preset() {
    let built = kit().build(48_000).unwrap();
    assert_eq!(built.rate(), 48_000);
    for instrument in [Instrument::HiHat, Instrument::Crash] {
        assert_eq!(
            built.sound(instrument),
            Some(&preset_sound(Preset::Electro, instrument, 48_000)),
            "{instrument:?}"
        );
    }
    let snare = built.sound(Instrument::Snare).unwrap();
    assert_ne!(
        snare,
        &preset_sound(Preset::Electro, Instrument::Snare, 48_000)
    );
    let (normal, _) = snare.hit(drum_patterns::HitKind::Normal);
    let (ghost, _) = snare.hit(drum_patterns::HitKind::Ghost);
    assert_ne!(normal, ghost, "the ghost sample plays for ghost notes");
}

#[test]
fn a_kit_keeps_the_balance_it_was_recorded_with() {
    let mut kit = UserKit::new(Preset::Rock);
    let file = |level| Some(Sample::new("x.wav", wav_at(300.0, level)));
    kit.set(Instrument::Snare, Layer::Normal, file(0.5))
        .unwrap();
    kit.set(Instrument::HiHat, Layer::Normal, file(0.125))
        .unwrap();
    let built = kit.build(44_100).unwrap();
    let peak = |i| {
        let (samples, _) = built.sound(i).unwrap().hit(drum_patterns::HitKind::Accent);
        20.0 * samples.iter().fold(0f32, |m, v| m.max(v.abs())).log10()
    };
    assert!(
        peak(Instrument::Snare).abs() < 0.5,
        "the loudest at full scale"
    );
    assert!(
        (peak(Instrument::HiHat) + 12.0).abs() < 0.5,
        "the hi-hat 12 dB under, as recorded"
    );
}

#[test]
fn a_ghost_needs_a_normal_sample_and_goes_with_it() {
    let mut kit = kit();
    assert_eq!(
        kit.set(Instrument::HiHat, Layer::Ghost, sample("g.wav", 300.0)),
        Err(NeedsNormal)
    );
    kit.set(Instrument::Snare, Layer::Normal, None).unwrap();
    assert_eq!(kit.samples(Instrument::Snare), &Samples::default());
}

#[test]
fn a_file_that_isnt_audio_names_its_instrument() {
    let mut kit = UserKit::new(Preset::Rock);
    kit.set(
        Instrument::Crash,
        Layer::Normal,
        Some(Sample::new("notes.txt", b"not audio".to_vec())),
    )
    .unwrap();
    let (instrument, _) = kit.build(48_000).unwrap_err();
    assert_eq!(instrument, Instrument::Crash);
}

#[test]
fn a_kit_without_files_is_its_fill() {
    let mut kit = UserKit::new(Preset::Metal);
    assert!(!kit.has_files());
    assert_eq!(
        kit.build(48_000).unwrap(),
        crate::session_kit::preset_kit(Preset::Metal, 48_000)
    );
    kit.set(Instrument::Kick, Layer::Normal, sample("kick", 60.0))
        .unwrap();
    assert!(kit.has_files());
}
