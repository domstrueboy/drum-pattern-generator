use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::time::{Grid, TimeSignature};

/// Random's accents, each bar its own, then the feel.
fn written(bars: u8, feel: Feel, accents: u8, seed: u64) -> Pattern {
    let mut p = Pattern::new(TimeSignature::FOUR_FOUR, bars).unwrap();
    snare(&mut p);
    snare_accents_random(
        &mut p,
        accents,
        &Pins::NONE,
        &mut StdRng::seed_from_u64(seed),
    );
    snare_feel(&mut p, feel);
    p
}

/// Generate's accents, one bar's repeated, then the feel.
fn repeated(p: &mut Pattern, feel: Feel, accents: u8, seed: u64) {
    snare(p);
    snare_accents(p, accents, &Pins::NONE, &mut StdRng::seed_from_u64(seed));
    snare_feel(p, feel);
}

fn ticks_of(p: &Pattern, kind: HitKind) -> Vec<u32> {
    p.hits_of(Instrument::Snare)
        .filter(|h| h.kind == kind)
        .map(|h| h.tick)
        .collect()
}

#[test]
fn basic_puts_the_snare_on_two_and_four() {
    let p = written(1, Feel::Basic, 0, 1);
    assert_eq!(ticks_of(&p, HitKind::Normal), [12, 36]);
}

#[test]
fn half_time_puts_the_snare_on_three() {
    let p = written(1, Feel::HalfTime, 0, 1);
    assert_eq!(ticks_of(&p, HitKind::Normal), [24]);
}

#[test]
fn double_time_puts_the_snare_on_every_and() {
    let p = written(1, Feel::DoubleTime, 0, 1);
    assert_eq!(ticks_of(&p, HitKind::Normal), [6, 18, 30, 42]);
}

#[test]
fn every_bar_gets_the_main_hits() {
    let p = written(2, Feel::Basic, 0, 1);
    assert_eq!(ticks_of(&p, HitKind::Normal), [12, 36, 60, 84]);
}

#[test]
fn places_the_asked_accents_in_every_bar() {
    for accents in [2, 3, 4] {
        for seed in 0..20 {
            let p = written(3, Feel::Basic, accents, seed);
            for bar in 0..3 {
                let in_bar = ticks_of(&p, HitKind::Accent)
                    .into_iter()
                    .filter(|t| t / 48 == bar)
                    .count();
                assert_eq!(
                    in_bar, accents as usize,
                    "{accents} accents, seed {seed}, bar {bar}"
                );
            }
        }
    }
}

#[test]
fn accents_sit_on_8ths_off_two_and_four_whatever_the_feel() {
    for feel in [Feel::Basic, Feel::HalfTime, Feel::DoubleTime] {
        for seed in 0..50 {
            let p = written(2, feel, 4, seed);
            for tick in ticks_of(&p, HitKind::Accent) {
                assert_eq!(tick % 6, 0, "{feel:?} seed {seed}: {tick} is off the 8ths");
                assert!(
                    ![12, 36].contains(&(tick % 48)),
                    "{feel:?} seed {seed}: {tick} is on 2 or 4"
                );
            }
        }
    }
}

#[test]
fn accents_beyond_the_free_8ths_fill_them_all() {
    // Basic leaves 1и, 2и, 3, 3и and 4и free; the 1 is the kick's.
    let p = written(1, Feel::Basic, 6, 1);
    assert_eq!(ticks_of(&p, HitKind::Accent), [6, 18, 24, 30, 42]);
}

#[test]
fn a_feel_moves_only_the_main_hits() {
    for feel in [Feel::HalfTime, Feel::DoubleTime] {
        for seed in 0..20 {
            let basic = written(2, Feel::Basic, 2, seed);
            let moved = written(2, feel, 2, seed);
            assert_eq!(
                ticks_of(&moved, HitKind::Accent),
                ticks_of(&basic, HitKind::Accent),
                "{feel:?} seed {seed}"
            );
        }
    }
}

#[test]
fn the_moved_snare_takes_the_kicks_place() {
    let mut p = with_kicks(&[0, 6, 24, 30, 48]);
    snare(&mut p);
    snare_feel(&mut p, Feel::HalfTime);
    let kicks: Vec<u32> = p.hits_of(Instrument::Kick).map(|h| h.tick).collect();
    assert_eq!(kicks, [0, 6, 30, 48]);

    let mut p = with_kicks(&[0, 6, 24, 30, 48]);
    snare(&mut p);
    snare_feel(&mut p, Feel::DoubleTime);
    let kicks: Vec<u32> = p.hits_of(Instrument::Kick).map(|h| h.tick).collect();
    assert_eq!(kicks, [0, 24, 48]);
}

#[test]
fn an_accent_under_the_moved_snare_stays_an_accent() {
    let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 1).unwrap();
    snare(&mut p);
    p.set(Hit::new(18, Instrument::Snare, HitKind::Accent))
        .unwrap();
    snare_feel(&mut p, Feel::DoubleTime);
    assert_eq!(ticks_of(&p, HitKind::Accent), [18]);
    assert_eq!(ticks_of(&p, HitKind::Normal), [6, 30, 42]);
}

#[test]
fn a_ghost_note_under_the_moved_snare_becomes_the_main_hit() {
    let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 1).unwrap();
    snare(&mut p);
    p.set(Hit::new(24, Instrument::Snare, HitKind::Ghost))
        .unwrap();
    p.set(Hit::new(27, Instrument::Snare, HitKind::Ghost))
        .unwrap();
    snare_feel(&mut p, Feel::HalfTime);
    assert_eq!(ticks_of(&p, HitKind::Normal), [24]);
    assert_eq!(ticks_of(&p, HitKind::Ghost), [27]);
}

#[test]
fn basic_leaves_the_pattern_as_it_is() {
    for seed in 0..20 {
        let mut p = with_kicks(&[0, 6, 30, 48, 66]);
        snare(&mut p);
        snare_accents_random(&mut p, 3, &Pins::NONE, &mut StdRng::seed_from_u64(seed));
        let before = p.clone();
        snare_feel(&mut p, Feel::Basic);
        assert_eq!(p, before, "seed {seed}");
    }
}

#[test]
fn accents_leave_the_one_to_the_kick() {
    for feel in [Feel::Basic, Feel::HalfTime, Feel::DoubleTime] {
        for seed in 0..50 {
            let p = written(2, feel, 4, seed);
            for tick in ticks_of(&p, HitKind::Accent) {
                assert_ne!(tick % 48, 0, "{feel:?} seed {seed}: an accent on the 1");
            }
        }
    }
}

#[test]
fn a_single_accent_is_placed() {
    for seed in 0..20 {
        assert_eq!(
            ticks_of(&written(2, Feel::Basic, 1, seed), HitKind::Accent).len(),
            2
        );
    }
}

#[test]
fn the_same_seed_writes_the_same_snare() {
    assert_eq!(written(4, Feel::Basic, 3, 7), written(4, Feel::Basic, 3, 7));
}

#[test]
fn different_seeds_vary_the_accents() {
    let variants: HashSet<Vec<u32>> = (0..20)
        .map(|seed| ticks_of(&written(1, Feel::Basic, 2, seed), HitKind::Accent))
        .collect();
    assert!(variants.len() > 5, "only {} variants", variants.len());
}

fn with_kicks(ticks: &[u32]) -> Pattern {
    let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 2).unwrap();
    for &tick in ticks {
        p.set(Hit::new(tick, Instrument::Kick, HitKind::Normal))
            .unwrap();
    }
    p
}

#[test]
fn accents_avoid_the_kicks() {
    let kicks = [0, 24, 30, 48, 66];
    for seed in 0..50 {
        let mut p = with_kicks(&kicks);
        snare(&mut p);
        snare_accents_random(&mut p, 4, &Pins::NONE, &mut StdRng::seed_from_u64(seed));
        for tick in ticks_of(&p, HitKind::Accent) {
            assert!(
                !kicks.contains(&tick),
                "seed {seed}: accent on the kick at {tick}"
            );
        }
    }
}

#[test]
fn kicks_on_every_free_8th_leave_no_room_for_accents() {
    // Basic leaves 1, 1и, 2и, 3, 3и, 4и free in bar 1.
    let mut p = with_kicks(&[0, 6, 18, 24, 30, 42]);
    snare(&mut p);
    snare_accents_random(&mut p, 4, &Pins::NONE, &mut StdRng::seed_from_u64(1));
    assert!(ticks_of(&p, HitKind::Accent).iter().all(|&t| t >= 48));
    assert_eq!(
        ticks_of(&p, HitKind::Accent).len(),
        4,
        "bar 2 still has room"
    );
}

#[test]
fn rewrites_the_snare_as_two_and_four_only() {
    let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 1).unwrap();
    p.set(Hit::new(3, Instrument::Snare, HitKind::Ghost))
        .unwrap();
    p.set(Hit::new(0, Instrument::Kick, HitKind::Normal))
        .unwrap();

    snare(&mut p);

    assert_eq!(ticks_of(&p, HitKind::Normal), [12, 36]);
    assert_eq!(p.get(3, Instrument::Snare), None);
    assert!(p.get(0, Instrument::Kick).is_some());
}

#[test]
fn defaults_to_basic() {
    assert_eq!(Feel::default(), Feel::Basic);
}

#[test]
fn generate_repeats_one_bar_of_accents_in_every_bar() {
    for seed in 0..20 {
        let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 4).unwrap();
        repeated(&mut p, Feel::Basic, 3, seed);
        let accents = ticks_of(&p, HitKind::Accent);
        let first: Vec<u32> = accents.iter().copied().filter(|t| *t < 48).collect();
        assert_eq!(first.len(), 3, "seed {seed}");
        let every_bar: Vec<u32> = (0..4)
            .flat_map(|bar| first.iter().map(move |t| bar * 48 + t))
            .collect();
        assert_eq!(accents, every_bar, "seed {seed}");
    }
}

#[test]
fn generate_keeps_off_a_kick_in_any_bar() {
    // Bar 2 has kicks on 1и, 2и and 3и, so of Basic's free 8ths only 3
    // and 4и are free in both bars.
    for seed in 0..20 {
        let mut p = with_kicks(&[54, 66, 78]);
        repeated(&mut p, Feel::Basic, 4, seed);
        let first: Vec<u32> = ticks_of(&p, HitKind::Accent)
            .into_iter()
            .filter(|t| *t < 48)
            .collect();
        assert_eq!(first, [24, 42], "seed {seed}");
    }
}

#[test]
fn accents_again_replace_only_the_accents() {
    let mut p = written(1, Feel::Basic, 2, 1);
    p.set(Hit::new(3, Instrument::Snare, HitKind::Ghost))
        .unwrap();
    snare_accents(&mut p, 1, &Pins::NONE, &mut StdRng::seed_from_u64(2));
    assert_eq!(ticks_of(&p, HitKind::Accent).len(), 1);
    assert_eq!(ticks_of(&p, HitKind::Normal), [12, 36]);
    assert_eq!(ticks_of(&p, HitKind::Ghost), [3]);
}

fn accents_in_bar(p: &Pattern, bar: u32) -> Vec<u32> {
    ticks_of(p, HitKind::Accent)
        .into_iter()
        .filter(|t| t / 48 == bar)
        .map(|t| t % 48)
        .collect()
}

/// Two bars of the basic snare, then Generate's accents with `pins`.
fn pinned(accents: u8, pins: &Pins, seed: u64) -> Pattern {
    let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 2).unwrap();
    snare(&mut p);
    snare_accents(&mut p, accents, pins, &mut StdRng::seed_from_u64(seed));
    p
}

#[test]
fn a_pinned_accent_adds_one_to_every_bar() {
    let pins = Pins::new([30], []);
    for seed in 0..20 {
        let p = pinned(2, &pins, seed);
        for bar in 0..2 {
            let accents = accents_in_bar(&p, bar);
            assert_eq!(accents.len(), 3, "seed {seed}: {accents:?}");
            assert!(accents.contains(&30), "seed {seed}: {accents:?}");
        }
    }
}

#[test]
fn an_accent_tapped_away_leaves_its_place_and_one_fewer() {
    let pins = Pins::new([], [30]);
    for seed in 0..20 {
        let p = pinned(2, &pins, seed);
        for bar in 0..2 {
            let accents = accents_in_bar(&p, bar);
            assert_eq!(accents.len(), 1, "seed {seed}: {accents:?}");
            assert!(!accents.contains(&30), "seed {seed}: {accents:?}");
        }
    }
}

#[test]
fn a_random_accent_pinned_in_one_bar_adds_to_that_bar_only() {
    let pins = Pins::new([48 + 30], []);
    for seed in 0..20 {
        let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 2).unwrap();
        snare(&mut p);
        snare_accents_random(&mut p, 2, &pins, &mut StdRng::seed_from_u64(seed));
        assert_eq!(accents_in_bar(&p, 0).len(), 2, "seed {seed}");
        let second = accents_in_bar(&p, 1);
        assert_eq!(second.len(), 3, "seed {seed}: {second:?}");
        assert!(second.contains(&30), "seed {seed}: {second:?}");
    }
}

#[test]
fn on_the_triplet_grid_accents_take_8th_triplets_and_double_time_the_third() {
    for seed in 0..30 {
        let mut p = Pattern::new(TimeSignature::FOUR_FOUR, 2)
            .unwrap()
            .with_grid(Grid::Triplet);
        snare(&mut p);
        snare_accents_random(&mut p, 3, &Pins::NONE, &mut StdRng::seed_from_u64(seed));
        let accents = ticks_of(&p, HitKind::Accent);
        assert_eq!(accents.len(), 6, "seed {seed}");
        assert!(
            accents.iter().all(|t| t % 4 == 0),
            "seed {seed}: {accents:?}"
        );
        snare_feel(&mut p, Feel::DoubleTime);
        let main: Vec<u32> = p
            .hits_of(Instrument::Snare)
            .filter(|h| h.tick < 48 && h.tick % 12 == 8)
            .map(|h| h.tick)
            .collect();
        assert_eq!(main, [8, 20, 32, 44], "seed {seed}");
    }
}
