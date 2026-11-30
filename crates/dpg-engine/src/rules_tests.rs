use super::*;

fn heard(skip: Option<BarSkip>, bars: u64) -> Vec<u64> {
    (0..bars).filter(|&b| BarSkip::allows(skip, b)).collect()
}

#[test]
fn two_one_plays_two_bars_then_rests_one() {
    assert_eq!(heard(BarSkip::new(2, 1), 9), [0, 1, 3, 4, 6, 7]);
}

#[test]
fn inverted_rests_longer_than_it_plays() {
    let one_two = BarSkip::new(2, 1).unwrap().inverted();
    assert_eq!((one_two.play(), one_two.skip()), (1, 2));
    assert_eq!(heard(Some(one_two), 9), [0, 3, 6]);
}

#[test]
fn off_plays_every_bar() {
    assert_eq!(heard(None, 4), [0, 1, 2, 3]);
}

#[test]
fn a_round_needs_bars_on_both_sides() {
    assert_eq!(BarSkip::new(0, 1), None);
    assert_eq!(BarSkip::new(8, 0), None);
}

#[test]
fn bar_skip_survives_an_atomic() {
    for skip in [None, BarSkip::new(1, 3), BarSkip::new(8, 8)] {
        assert_eq!(BarSkip::unpack(BarSkip::pack(skip)), skip);
    }
}

#[test]
fn the_crash_plays_never_once_or_every_few_bars() {
    let on = |crash: CrashRule| -> Vec<u64> { (0..17).filter(|&b| crash.plays(b)).collect() };
    assert_eq!(on(CrashRule::Never), []);
    assert_eq!(on(CrashRule::Once), [0]);
    assert_eq!(on(CrashRule::Every(4)), [0, 4, 8, 12, 16]);
    assert_eq!(on(CrashRule::Every(8)), [0, 8, 16]);
}

#[test]
fn the_crash_survives_an_atomic() {
    for crash in [
        CrashRule::Never,
        CrashRule::Once,
        CrashRule::Every(4),
        CrashRule::Every(16),
    ] {
        assert_eq!(CrashRule::unpack(crash.pack()), crash);
    }
}

/// The hits [`hits_at`] hands out at each tick in `ticks`.
fn hits(
    laps: &[Pattern],
    ticks: std::ops::Range<u64>,
    skip: Option<BarSkip>,
    crash: CrashRule,
) -> Vec<(u64, Instrument)> {
    let mut out = Vec::new();
    for tick in ticks {
        hits_at(laps, tick, 48, skip, crash, |i, _| out.push((tick, i)));
    }
    out
}

fn bar_with(hits: &[(u32, Instrument)]) -> Pattern {
    let mut p = Pattern::new(drum_patterns::TimeSignature::FOUR_FOUR, 1).unwrap();
    for &(tick, instrument) in hits {
        p.set(drum_patterns::Hit {
            tick,
            instrument,
            kind: HitKind::Normal,
        })
        .unwrap();
    }
    p
}

#[test]
fn laps_take_turns_and_the_crash_rule_marks_bars() {
    let laps = [
        bar_with(&[(24, Instrument::Snare)]),
        bar_with(&[(12, Instrument::Kick)]),
    ];
    assert_eq!(
        hits(&laps, 0..144, None, CrashRule::Every(2)),
        [
            (0, Instrument::Crash),
            (24, Instrument::Snare),
            (60, Instrument::Kick),
            (96, Instrument::Crash),
            (120, Instrument::Snare),
        ]
    );
}

#[test]
fn a_silent_bar_has_no_hits_and_a_pattern_crash_isnt_doubled() {
    let laps = [bar_with(&[(0, Instrument::Crash), (24, Instrument::Snare)])];
    assert_eq!(
        hits(&laps, 0..96, BarSkip::new(1, 1), CrashRule::Every(1)),
        [(0, Instrument::Crash), (24, Instrument::Snare)]
    );
}
