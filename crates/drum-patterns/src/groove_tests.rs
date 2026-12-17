use super::*;
use crate::pattern::{HitKind, Instrument};

fn count(p: &Pattern, instrument: Instrument, kind: HitKind) -> usize {
    p.hits_of(instrument).filter(|h| h.kind == kind).count()
}

fn ticks(p: &Pattern, instrument: Instrument) -> Vec<u32> {
    p.hits_of(instrument).map(|h| h.tick).collect()
}

fn busy() -> Groove {
    Groove {
        bars: 2,
        hi_hat: NoteValue::Sixteenth,
        hi_hat_random: Some(50),
        accents: 2,
        ghosts: 2,
        ghost_level: 2,
        base_kicks: 2,
        extra_kicks: 1,
        extra_kick_level: 2,
        seed: 7,
        ..Groove::default()
    }
}

#[test]
fn the_default_is_a_plain_rock_bar() {
    let p = Groove::default().build().unwrap();
    assert_eq!(p.bars(), 1);
    assert_eq!(ticks(&p, Instrument::HiHat), [0, 6, 12, 18, 24, 30, 36, 42]);
    assert_eq!(ticks(&p, Instrument::Snare), [12, 36]);
    assert_eq!(p.hits_of(Instrument::Kick).count(), 2);
}

#[test]
fn every_part_gets_what_it_asks_for() {
    for seed in 0..30 {
        let p = Groove { seed, ..busy() }.build().unwrap();
        // Two bars of: 2 main hits, 2 accents, 2 ghosts, 2 + 1 kicks, 4 beats.
        assert_eq!(
            count(&p, Instrument::Snare, HitKind::Normal),
            4,
            "seed {seed}"
        );
        assert_eq!(
            count(&p, Instrument::Snare, HitKind::Accent),
            4,
            "seed {seed}"
        );
        assert_eq!(
            count(&p, Instrument::Snare, HitKind::Ghost),
            4,
            "seed {seed}"
        );
        assert_eq!(p.hits_of(Instrument::Kick).count(), 6, "seed {seed}");
        assert!(p.hits_of(Instrument::HiHat).count() >= 8, "seed {seed}");
    }
}

#[test]
fn kicks_and_snare_never_share_a_tick() {
    for seed in 0..30 {
        let p = Groove { seed, ..busy() }.build().unwrap();
        let snare = ticks(&p, Instrument::Snare);
        assert!(
            ticks(&p, Instrument::Kick)
                .iter()
                .all(|t| !snare.contains(t)),
            "seed {seed}"
        );
    }
}

#[test]
fn the_same_groove_builds_the_same_pattern() {
    assert_eq!(busy().build(), busy().build());
}

#[test]
fn another_seed_builds_another_pattern() {
    let other = Groove { seed: 8, ..busy() };
    assert_ne!(busy().build(), other.build());
}

#[test]
fn more_ghosts_leave_the_kicks_where_they_were() {
    // Ghosts come after the kicks, so they can't move them.
    let more = Groove {
        ghosts: 3,
        ..busy()
    };
    let kicks = |g: Groove| ticks(&g.build().unwrap(), Instrument::Kick);
    assert_eq!(kicks(busy()), kicks(more));
}

#[test]
fn a_pulse_ignores_the_seed() {
    let hats = |seed| {
        ticks(
            &Groove {
                seed,
                ..Groove::default()
            }
            .build()
            .unwrap(),
            Instrument::HiHat,
        )
    };
    assert_eq!(hats(1), hats(2));
}

#[test]
fn bars_out_of_range_are_an_error() {
    let g = Groove {
        bars: 0,
        ..Groove::default()
    };
    assert_eq!(g.build(), Err(PatternError::BarsOutOfRange(0)));
}

#[test]
fn half_and_double_time_move_only_the_snare() {
    for feel in [Feel::HalfTime, Feel::DoubleTime] {
        for seed in 0..30 {
            let basic = Groove { seed, ..busy() }.build().unwrap();
            let moved = Groove {
                feel,
                seed,
                ..busy()
            }
            .build()
            .unwrap();
            let main: Vec<u32> = moved
                .hits_of(Instrument::Snare)
                .filter(|h| h.kind != HitKind::Ghost)
                .map(|h| h.tick)
                .collect();
            let kept: Vec<u32> = ticks(&basic, Instrument::Kick)
                .into_iter()
                .filter(|t| !main.contains(t))
                .collect();
            assert_eq!(
                ticks(&moved, Instrument::Kick),
                kept,
                "{feel:?} seed {seed}"
            );
            assert_eq!(
                ticks(&moved, Instrument::HiHat),
                ticks(&basic, Instrument::HiHat),
                "{feel:?} seed {seed}"
            );
            for tick in ticks(&moved, Instrument::Kick) {
                assert!(
                    ![12, 36].contains(&(tick % 48)),
                    "{feel:?} seed {seed}: a kick on 2 or 4 at {tick}"
                );
            }
        }
    }
}

#[test]
fn a_triplet_pulse_builds_the_whole_groove_on_triplets() {
    for hi_hat in [
        NoteValue::QuarterTriplet,
        NoteValue::EighthTriplet,
        NoteValue::SixteenthTriplet,
    ] {
        let groove = Groove { hi_hat, ..busy() };
        let p = groove.build().unwrap();
        assert_eq!(p.grid(), crate::time::Grid::Triplet);
        let off: Vec<u32> = p
            .hits()
            .iter()
            .map(|h| h.tick)
            .filter(|t| t % 2 != 0)
            .collect();
        assert!(off.is_empty(), "{hi_hat:?}: {off:?} off the 16th triplets");
        assert!(
            p.hits()
                .iter()
                .all(|h| h.tick % 12 != 3 && h.tick % 12 != 9)
        );
    }
    assert_eq!(busy().build().unwrap().grid(), crate::time::Grid::Straight);
}
