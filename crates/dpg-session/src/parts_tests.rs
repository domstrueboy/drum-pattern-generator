use drum_patterns::{HitKind, Instrument};

use super::*;

fn parts() -> (Parts, StdRng) {
    let mut rng = StdRng::seed_from_u64(7);
    (Parts::new(&mut rng), rng)
}

fn ticks(pattern: &Pattern, instrument: Instrument, kind: Option<HitKind>) -> Vec<u32> {
    pattern
        .hits_of(instrument)
        .filter(|h| kind.is_none_or(|k| h.kind == k))
        .map(|h| h.tick)
        .collect()
}

fn ghosts(pattern: &Pattern) -> Vec<u32> {
    ticks(pattern, Instrument::Snare, Some(HitKind::Ghost))
}

#[test]
fn new_parts_play_the_default_groove() {
    let (parts, _) = parts();
    let p = &parts.build();
    assert_eq!(
        ticks(p, Instrument::HiHat, None),
        [0, 6, 12, 18, 24, 30, 36, 42]
    );
    assert_eq!(ticks(p, Instrument::Snare, None), [12, 36]);
    assert_eq!(ticks(p, Instrument::Kick, None).len(), 2);
}

#[test]
fn the_same_parts_build_the_same_pattern() {
    let (parts, _) = parts();
    assert_eq!(parts.build(), parts.clone().build());
}

#[test]
fn bars_stay_in_range() {
    let (mut parts, _) = parts();
    parts.set_bars(9);
    assert_eq!(parts.bars, MAX_BARS);
    parts.set_bars(0);
    assert_eq!(parts.bars, 1);
    parts.set_bars(2);
    assert_eq!(parts.build().bars(), 2);
}

#[test]
fn generate_makes_ghost_notes_harder_up_to_the_top() {
    let (mut parts, mut rng) = parts();
    parts.set_ghosts(3);
    assert_eq!(parts.ghosts.level(), 1);
    for expected in [2, 3, 4, 4] {
        parts.generate_ghosts(&mut rng);
        assert_eq!(parts.ghosts.level(), expected);
    }
}

#[test]
fn a_new_ghost_count_starts_the_ladder_again() {
    let (mut parts, mut rng) = parts();
    parts.set_ghosts(2);
    parts.generate_ghosts(&mut rng);
    parts.set_ghosts(3);
    assert_eq!(parts.ghosts, Ladder::new(3));
}

#[test]
fn a_feel_moves_the_snare_and_drops_only_the_kicks_under_it() {
    let (mut parts, _) = parts();
    parts.set_bars(4);
    parts.set_base_kicks(6);
    parts.set_extra_kicks(2);
    let basic = parts.build();
    parts.set_feel(Feel::HalfTime);
    let half = parts.build();
    let threes: Vec<u32> = (0..4).map(|bar| bar * 48 + 24).collect();
    assert_eq!(
        ticks(&half, Instrument::Snare, Some(HitKind::Normal)),
        threes
    );
    let kept: Vec<u32> = ticks(&basic, Instrument::Kick, None)
        .into_iter()
        .filter(|t| !threes.contains(t))
        .collect();
    assert_eq!(ticks(&half, Instrument::Kick, None), kept);
    assert_eq!(
        ticks(&half, Instrument::HiHat, None),
        ticks(&basic, Instrument::HiHat, None)
    );
}

#[test]
fn ghost_notes_move_only_the_ghost_notes() {
    let (mut parts, mut rng) = parts();
    parts.set_ghosts(2);
    let before = parts.build();
    parts.generate_ghosts(&mut rng);
    let after = parts.build();
    assert_ne!(ghosts(&before), ghosts(&after));
    let others = |p: &Pattern| {
        p.hits()
            .iter()
            .filter(|h| h.kind != HitKind::Ghost)
            .copied()
            .collect::<Vec<_>>()
    };
    assert_eq!(others(&before), others(&after));
}

fn press(parts: &mut Parts, part: RandomPart, step: RandomStep, rng: &mut StdRng) {
    parts.random(part, step, rng);
}

#[test]
fn ghost_random_spreads_its_count_over_the_pattern() {
    let (mut parts, mut rng) = parts();
    parts.set_bars(4);
    parts.set_ghosts(1);
    parts.set_ghost_random_count(6);
    press(&mut parts, RandomPart::Ghosts, RandomStep::Fresh, &mut rng);
    let notes = ghosts(&parts.build());
    assert_eq!(notes.len(), 6, "{notes:?}");
    let per_bar = |bar: u32| notes.iter().filter(|t| **t / 48 == bar).count();
    assert!(
        (0..4).all(|bar| (1..=2).contains(&per_bar(bar))),
        "{notes:?}"
    );
}

#[test]
fn ghost_generate_turns_random_off_and_keeps_its_variants() {
    let (mut parts, mut rng) = parts();
    parts.set_ghosts(2);
    press(&mut parts, RandomPart::Ghosts, RandomStep::Fresh, &mut rng);
    parts.generate_ghosts(&mut rng);
    assert!(!parts.ghost_random.on());
    assert_eq!(parts.ghosts.level(), 2);
    assert_eq!(ghosts(&parts.build()).len(), 2);
    press(&mut parts, RandomPart::Ghosts, RandomStep::Back, &mut rng);
    assert!(parts.ghost_random.on(), "back plays the one heard");
    assert_eq!(parts.ghost_random.len(), 1);
}

#[test]
fn ghost_random_plays_at_the_level_reached() {
    let (mut parts, mut rng) = parts();
    parts.set_bars(2);
    parts.set_ghosts(1);
    parts.set_ghost_random_count(16);
    press(&mut parts, RandomPart::Ghosts, RandomStep::Fresh, &mut rng);
    let level_one = ghosts(&parts.build());
    assert!(
        level_one.iter().all(|t| t % 6 == 3),
        "16th off-beats only: {level_one:?}"
    );
}

#[test]
fn accent_random_places_each_bar_its_own() {
    let (mut parts, mut rng) = parts();
    parts.set_bars(4);
    parts.set_base_kicks(0);
    parts.set_accents(1);
    let accents = |p: &Parts| ticks(&p.build(), Instrument::Snare, Some(HitKind::Accent));
    let generated = accents(&parts);
    let first = generated[0] % 48;
    assert!(generated.iter().all(|t| t % 48 == first), "{generated:?}");
    let varied = (0..8).any(|_| {
        press(&mut parts, RandomPart::Accents, RandomStep::Fresh, &mut rng);
        let a = accents(&parts);
        a.iter().any(|t| t % 48 != a[0] % 48)
    });
    assert!(varied);
    parts.set_accents(2);
    assert!(parts.accent_random.on(), "a count keeps Random");
    assert_eq!(accents(&parts).len(), 8);
}

#[test]
fn kick_random_replaces_base_and_extra_kicks_until_either_is_chosen() {
    let (mut parts, mut rng) = parts();
    parts.set_bars(4);
    parts.set_extra_kicks(2);
    let kicks = |p: &Parts| ticks(&p.build(), Instrument::Kick, None);
    let generated = kicks(&parts);
    press(&mut parts, RandomPart::Kicks, RandomStep::Fresh, &mut rng);
    let random = kicks(&parts);
    assert_eq!(random.len(), 4 + usize::from(KICK_RANDOM_COUNT));
    assert!((0..4).all(|bar| random.contains(&(bar * 48))), "{random:?}");
    parts.set_extra_kicks(2);
    assert!(!parts.kick_random.on());
    assert_eq!(kicks(&parts), generated, "the same count, the same seed");
}

#[test]
fn hi_hat_random_plays_a_fresh_variant_and_steps_back_and_forward() {
    let (mut parts, mut rng) = parts();
    let hats = |p: &Parts| ticks(&p.build(), Instrument::HiHat, None);
    parts.set_pulse(NoteValue::Sixteenth);
    press(&mut parts, RandomPart::HiHat, RandomStep::Fresh, &mut rng);
    assert!(parts.hi_hat_random.on());
    let first = hats(&parts);
    press(&mut parts, RandomPart::HiHat, RandomStep::Fresh, &mut rng);
    let second = hats(&parts);
    assert_ne!(first, second);
    let at = |p: &Parts| (p.hi_hat_random.len(), p.hi_hat_random.index());
    assert_eq!(at(&parts), (2, 1));
    press(&mut parts, RandomPart::HiHat, RandomStep::Back, &mut rng);
    assert_eq!(hats(&parts), first);
    press(&mut parts, RandomPart::HiHat, RandomStep::Back, &mut rng);
    assert_eq!(at(&parts), (2, 0), "the oldest is as far back as it goes");
    press(&mut parts, RandomPart::HiHat, RandomStep::Forward, &mut rng);
    press(&mut parts, RandomPart::HiHat, RandomStep::Forward, &mut rng);
    assert_eq!(hats(&parts), second, "the newest is as far on");
}

#[test]
fn random_remembers_the_latest_variants() {
    let (mut parts, mut rng) = parts();
    let seeds: Vec<u64> = (0..MAX_VARIANTS + 8)
        .map(|_| {
            press(&mut parts, RandomPart::HiHat, RandomStep::Fresh, &mut rng);
            parts.hi_hat_random.seeds[parts.hi_hat_random.index()]
        })
        .collect();
    assert_eq!(parts.hi_hat_random.seeds, seeds[8..]);
    assert_eq!(parts.hi_hat_random.index(), MAX_VARIANTS - 1);
}

#[test]
fn back_after_a_pulse_plays_random_again() {
    let (mut parts, mut rng) = parts();
    press(&mut parts, RandomPart::HiHat, RandomStep::Fresh, &mut rng);
    press(&mut parts, RandomPart::HiHat, RandomStep::Fresh, &mut rng);
    parts.set_pulse(NoteValue::Eighth);
    press(&mut parts, RandomPart::HiHat, RandomStep::Back, &mut rng);
    assert!(parts.hi_hat_random.on());
    assert_eq!(parts.hi_hat_random.index(), 0);
}

#[test]
fn back_and_forward_do_nothing_before_random() {
    let (mut parts, mut rng) = parts();
    let before = parts.build();
    let all = [
        RandomPart::HiHat,
        RandomPart::Accents,
        RandomPart::Ghosts,
        RandomPart::Kicks,
    ];
    for part in all {
        press(&mut parts, part, RandomStep::Back, &mut rng);
        press(&mut parts, part, RandomStep::Forward, &mut rng);
    }
    assert!(!parts.hi_hat_random.on());
    assert_eq!(parts.build(), before);
}

#[test]
fn choosing_a_pulse_turns_random_off() {
    let (mut parts, mut rng) = parts();
    press(&mut parts, RandomPart::HiHat, RandomStep::Fresh, &mut rng);
    parts.set_pulse(NoteValue::Sixteenth);
    assert!(!parts.hi_hat_random.on());
    assert_eq!(ticks(&parts.build(), Instrument::HiHat, None).len(), 16);
}

#[test]
fn a_dotted_pulse_starts_on_the_one_and_random_keeps_to_it() {
    let (mut parts, mut rng) = parts();
    parts.set_pulse(NoteValue::DottedEighth);
    let hats = |parts: &Parts| ticks(&parts.build(), Instrument::HiHat, None);
    assert_eq!(hats(&parts), [0, 9, 18, 27, 36, 45]);
    press(&mut parts, RandomPart::HiHat, RandomStep::Fresh, &mut rng);
    parts.set_density(0);
    assert_eq!(hats(&parts), [0, 36], "only the beats it lands on");
}

#[test]
fn accents_move_on_generate_not_on_a_count() {
    let (mut parts, mut rng) = parts();
    parts.set_base_kicks(0);
    let accents = |parts: &Parts| ticks(&parts.build(), Instrument::Snare, Some(HitKind::Accent));
    parts.set_accents(2);
    let first = accents(&parts);
    assert_eq!(first.len(), 2);
    parts.set_accents(2);
    assert_eq!(accents(&parts), first);
    let moved = (0..8).any(|_| {
        parts.generate_accents(&mut rng);
        accents(&parts) != first
    });
    assert!(moved);
}

#[test]
fn generate_moves_base_kicks_but_keeps_their_count() {
    let (mut parts, mut rng) = parts();
    parts.set_base_kicks(3);
    let kicks = |parts: &Parts| ticks(&parts.build(), Instrument::Kick, None);
    let first = kicks(&parts);
    assert_eq!(first.len(), 3);
    let moved = (0..8).any(|_| {
        parts.generate_base_kicks(&mut rng);
        kicks(&parts) != first
    });
    assert!(moved);
    assert_eq!(kicks(&parts).len(), 3);
}

#[test]
fn extra_kicks_climb_their_own_ladder() {
    let (mut parts, mut rng) = parts();
    parts.set_extra_kicks(1);
    for expected in [2, 3, 3] {
        parts.generate_extra_kicks(&mut rng);
        assert_eq!(parts.extra_kicks.level(), expected);
    }
    let kicks = ticks(&parts.build(), Instrument::Kick, None);
    assert!(kicks.iter().any(|t| t % 6 != 0), "{kicks:?}");
}

#[test]
fn counts_are_capped() {
    let (mut parts, _) = parts();
    parts.set_accents(200);
    parts.set_ghosts(200);
    parts.set_density(200);
    parts.set_ghost_random_count(200);
    assert_eq!(parts.accents, MAX_COUNT);
    assert_eq!(parts.ghosts.count(), MAX_COUNT);
    assert_eq!(parts.density, 100);
    assert_eq!(parts.ghost_random_count, MAX_COUNT);
    parts.set_ghost_random_count(0);
    assert_eq!(parts.ghost_random_count, 1);
    parts.set_kick_random_count(200);
    assert_eq!(parts.kick_random_count, MAX_COUNT);
}
