use drum_patterns::{Hit, HitKind, Instrument, NoteValue};
use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::parts::RandomStep;

const SNARE: Instrument = Instrument::Snare;
const KICK: Instrument = Instrument::Kick;
const HI_HAT: Instrument = Instrument::HiHat;

/// Two bars with something in every counted part: 2 accents, 2 ghost
/// notes, 2 base kicks and an extra kick a bar.
fn worked() -> (Parts, StdRng) {
    let mut rng = StdRng::seed_from_u64(3);
    let mut parts = Parts::new(&mut rng);
    parts.set_bars(2);
    parts.set_accents(2);
    parts.set_ghosts(2);
    parts.set_extra_kicks(1);
    (parts, rng)
}

fn hits(parts: &Parts) -> Vec<Hit> {
    parts.build().hits().to_vec()
}

fn kind_at(parts: &Parts, tick: u32, instrument: Instrument) -> Option<HitKind> {
    parts.build().get(tick, instrument).map(|h| h.kind)
}

/// The first 16th between the 8ths of bar `bar` with no snare or kick.
fn free_sixteenth(parts: &Parts, bar: u32) -> u32 {
    let pattern = parts.build();
    (bar * 48..(bar + 1) * 48)
        .step_by(NoteValue::Sixteenth.ticks() as usize)
        .filter(|t| t % 6 != 0)
        .find(|&t| pattern.get(t, SNARE).is_none() && pattern.get(t, KICK).is_none())
        .expect("a free 16th")
}

/// The first 8th of bar `bar` with no snare or kick.
fn free_eighth(parts: &Parts, bar: u32) -> u32 {
    let pattern = parts.build();
    (bar * 48..(bar + 1) * 48)
        .step_by(6)
        .find(|&t| pattern.get(t, SNARE).is_none() && pattern.get(t, KICK).is_none())
        .expect("a free 8th")
}

#[test]
fn a_tapped_note_moves_nothing_else() {
    let (mut parts, _) = worked();
    let before = hits(&parts);
    let tick = free_sixteenth(&parts, 1);
    parts.set_note(tick, SNARE, Some(HitKind::Ghost));
    let mut expected = before;
    expected.push(Hit::new(tick, SNARE, HitKind::Ghost));
    expected.push(Hit::new(tick - 48, SNARE, HitKind::Ghost));
    let mut after = hits(&parts);
    after.sort_by_key(|h| (h.tick, h.instrument));
    expected.sort_by_key(|h| (h.tick, h.instrument));
    assert_eq!(after, expected, "Generate's ghosts repeat in every bar");
}

#[test]
fn a_tap_adds_to_its_parts_count_and_tapping_away_takes_from_it() {
    let (mut parts, _) = worked();
    let tick = free_sixteenth(&parts, 0);
    parts.set_note(tick, SNARE, Some(HitKind::Ghost));
    assert_eq!(parts.shown(Counted::Ghosts), (3, 3));
    assert_eq!(parts.ghosts.count, 0, "pinned: the pins are the count");

    let accent = parts
        .build()
        .hits_of(SNARE)
        .find(|h| h.kind == HitKind::Accent)
        .copied();
    parts.set_note(accent.unwrap().tick, SNARE, None);
    assert_eq!(parts.shown(Counted::Accents), (1, 1));
    let accents = parts
        .build()
        .hits_of(SNARE)
        .filter(|h| h.kind == HitKind::Accent)
        .count();
    assert_eq!(accents, 2, "one a bar: gone from both bars");
}

#[test]
fn a_kick_tapped_into_one_bar_changes_that_bar_only() {
    let (mut parts, _) = worked();
    let tick = free_eighth(&parts, 1);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    assert_eq!(parts.shown(Counted::BaseKicks), (2, 3));
    assert_eq!(kind_at(&parts, tick, KICK), Some(HitKind::Normal));
    assert_eq!(kind_at(&parts, tick - 48, KICK), None);
}

#[test]
fn generate_makes_its_part_afresh_and_keeps_the_count() {
    let (mut parts, mut rng) = worked();
    let tick = free_sixteenth(&parts, 0);
    parts.set_note(tick, SNARE, Some(HitKind::Ghost));
    parts.generate_ghosts(&mut rng);
    assert!(parts.taps.ghosts.is_none());
    assert_eq!(parts.ghosts.count, 3);
    assert!(parts.taps.accents.is_some(), "the other parts stay pinned");
    let ghosts = parts
        .build()
        .hits_of(SNARE)
        .filter(|h| h.kind == HitKind::Ghost)
        .count();
    assert_eq!(ghosts, 6);
}

#[test]
fn random_makes_its_part_afresh_too() {
    let (mut parts, mut rng) = worked();
    let tick = free_eighth(&parts, 0);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    parts.random(RandomPart::Kicks, RandomStep::Fresh, &mut rng);
    assert!(parts.taps.base_kicks.is_none() && parts.taps.extra_kicks.is_none());
    assert_eq!(parts.base_kicks, 3, "the count as the taps left it");
}

#[test]
fn a_count_lowered_below_its_pins_drops_the_latest() {
    let (mut parts, _) = worked();
    let tick = free_sixteenth(&parts, 0);
    parts.set_note(tick, SNARE, Some(HitKind::Ghost));
    let before: Vec<u32> = parts.taps.ghosts.as_ref().unwrap().on.clone();
    parts.set_ghosts(2);
    assert_eq!(parts.shown(Counted::Ghosts), (2, 2));
    assert_eq!(kind_at(&parts, tick, SNARE), None, "the latest pin went");
    let left = &parts.taps.ghosts.as_ref().unwrap().on;
    assert_eq!(left, &before[..2]);
}

#[test]
fn a_count_raised_adds_around_the_pins() {
    let (mut parts, _) = worked();
    let tick = free_sixteenth(&parts, 0);
    parts.set_note(tick, SNARE, Some(HitKind::Ghost));
    let before = hits(&parts);
    parts.set_ghosts(4);
    assert_eq!(parts.shown(Counted::Ghosts), (4, 4));
    let after = hits(&parts);
    assert!(before.iter().all(|h| after.contains(h)), "every note stays");
    assert_eq!(after.len(), before.len() + 2, "one more ghost in each bar");
}

fn ghost_ticks(parts: &Parts) -> Vec<u32> {
    let pattern = parts.build();
    let ghosts = pattern.hits_of(SNARE).filter(|h| h.kind == HitKind::Ghost);
    ghosts.map(|h| h.tick).collect()
}

#[test]
fn a_note_placed_by_a_raised_count_tapped_away_takes_one_from_it() {
    let (mut parts, _) = worked();
    parts.set_note(free_sixteenth(&parts, 0), SNARE, Some(HitKind::Ghost));
    let (_, shown) = parts.shown(Counted::Ghosts);
    parts.set_ghosts(shown + 1);
    let pins = parts.taps.ghosts.as_ref().unwrap().on.clone();
    let placed = ghost_ticks(&parts)
        .into_iter()
        .find(|t| *t < 48 && !pins.contains(t))
        .expect("a ghost the count placed");
    parts.set_note(placed, SNARE, None);
    assert_eq!(parts.shown(Counted::Ghosts), (shown, shown));
    assert_eq!(parts.taps.edits, [], "a pin taken away, not an edit");
    assert!(!parts.edited(SNARE));
    assert_eq!(kind_at(&parts, placed, SNARE), None);
    assert_eq!(
        kind_at(&parts, placed + 48, SNARE),
        None,
        "gone from both bars"
    );
}

#[test]
fn a_kick_placed_by_a_raised_count_tapped_away_takes_one_from_its_bar() {
    let (mut parts, _) = worked();
    parts.set_note(free_eighth(&parts, 1), KICK, Some(HitKind::Normal));
    parts.set_base_kicks(4);
    assert_eq!(parts.menu_counts().base_kicks, (3, 4));
    let pins = parts.taps.base_kicks.as_ref().unwrap().on.clone();
    let pattern = parts.build();
    let placed = pattern
        .hits_of(KICK)
        .map(|h| h.tick)
        .find(|t| *t < 48 && t % 6 == 0 && !pins.contains(t))
        .expect("a kick the count placed");
    parts.set_note(placed, KICK, None);
    assert_eq!(parts.menu_counts().base_kicks, (2, 4));
    assert_eq!(parts.taps.edits, []);
    assert_eq!(kind_at(&parts, placed, KICK), None);
}

#[test]
fn a_tap_with_counts_above_zero_moves_no_other_note() {
    let (mut parts, _) = worked();
    parts.set_note(free_sixteenth(&parts, 0), SNARE, Some(HitKind::Ghost));
    parts.set_ghosts(parts.shown(Counted::Ghosts).1 + 2);
    parts.set_base_kicks(parts.shown(Counted::BaseKicks).1 + 1);
    let before = hits(&parts);
    let tick = free_eighth(&parts, 1);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    let mut expected = before;
    expected.push(Hit::new(tick, KICK, HitKind::Normal));
    expected.sort_by_key(|h| (h.tick, h.instrument));
    let mut after = hits(&parts);
    after.sort_by_key(|h| (h.tick, h.instrument));
    assert_eq!(after, expected);
}

#[test]
fn the_hi_hat_and_the_main_hits_take_edits() {
    let (mut parts, _) = worked();
    parts.set_note(0, HI_HAT, None);
    parts.set_note(12, SNARE, None);
    assert_eq!(kind_at(&parts, 0, HI_HAT), None);
    assert_eq!(kind_at(&parts, 12, SNARE), None);
    assert_eq!(parts.taps.edits.len(), 2);
    assert!(
        parts.taps.accents.is_some(),
        "the first tap pins the groove"
    );

    parts.set_pulse(NoteValue::Sixteenth);
    assert!(kind_at(&parts, 0, HI_HAT).is_some());
    parts.set_feel(Feel::HalfTime);
    assert_eq!(parts.taps.edits, [], "the pulse and the feel start over");
}

#[test]
fn a_pinned_kick_stays_under_the_moved_snare() {
    let (mut parts, _) = worked();
    parts.set_note(0, HI_HAT, None);
    if kind_at(&parts, 24, KICK).is_none() {
        parts.set_note(24, KICK, Some(HitKind::Normal));
    }
    parts.set_feel(Feel::HalfTime);
    assert_eq!(kind_at(&parts, 24, SNARE), Some(HitKind::Normal));
    assert_eq!(kind_at(&parts, 24, KICK), Some(HitKind::Normal));
}

#[test]
fn a_kick_not_pinned_still_gives_way_to_the_moved_snare() {
    let (mut parts, _) = worked();
    let generated = kind_at(&parts, 24, KICK).is_some();
    parts.set_feel(Feel::HalfTime);
    assert!(generated, "seed 3 puts a kick on 3");
    assert_eq!(kind_at(&parts, 24, KICK), None);
}

#[test]
fn bars_added_repeat_the_bars_tapped() {
    let (mut parts, _) = worked();
    parts.set_bars(1);
    let tick = free_eighth(&parts, 0);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    let kicks = |parts: &Parts, bar: u32| -> Vec<u32> {
        let pattern = parts.build();
        let ticks = pattern.hits_of(KICK).map(|h| h.tick);
        ticks.filter(|t| t / 48 == bar).map(|t| t % 48).collect()
    };
    let first = kicks(&parts, 0);
    assert!(first.contains(&tick));
    parts.set_bars(3);
    for bar in 1..3 {
        assert_eq!(kicks(&parts, bar), first, "bar {bar}");
    }
}

#[test]
fn kick_randoms_1_tapped_away_stays_away_and_takes_no_count() {
    let (mut parts, mut rng) = worked();
    parts.random(RandomPart::Kicks, RandomStep::Fresh, &mut rng);
    let shown = parts.shown(Counted::Kicks);
    parts.set_note(48, KICK, None);
    assert_eq!(kind_at(&parts, 48, KICK), None);
    assert_eq!(kind_at(&parts, 0, KICK), Some(HitKind::Normal));
    assert_eq!(parts.shown(Counted::Kicks), shown);
    parts.set_note(48, KICK, Some(HitKind::Normal));
    assert_eq!(kind_at(&parts, 48, KICK), Some(HitKind::Normal));
    assert_eq!(parts.shown(Counted::Kicks), shown);
}

#[test]
fn a_note_set_as_it_is_or_on_the_crash_changes_nothing() {
    let (mut parts, _) = worked();
    parts.set_note(12, SNARE, Some(HitKind::Normal));
    parts.set_note(0, Instrument::Crash, Some(HitKind::Normal));
    parts.set_note(96, KICK, Some(HitKind::Normal));
    assert_eq!(parts.taps, Taps::default());
}

#[test]
fn an_accent_changed_to_a_ghost_moves_between_their_counts() {
    let (mut parts, _) = worked();
    let accent = parts
        .build()
        .hits_of(SNARE)
        .find(|h| h.kind == HitKind::Accent)
        .copied();
    let tick = accent.unwrap().tick;
    parts.set_note(tick, SNARE, Some(HitKind::Ghost));
    assert_eq!(kind_at(&parts, tick, SNARE), Some(HitKind::Ghost));
    assert_eq!(parts.shown(Counted::Accents), (1, 1));
    assert_eq!(parts.shown(Counted::Ghosts), (3, 3));
    assert_eq!(parts.taps.edits, []);
}

#[test]
fn plus_and_minus_on_a_range_move_every_bar() {
    let (mut parts, _) = worked();
    let tick = free_eighth(&parts, 1);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    assert_eq!(parts.menu_counts().base_kicks, (2, 3));
    parts.set_base_kicks(4);
    assert_eq!(parts.menu_counts().base_kicks, (3, 4));
    parts.set_base_kicks(3);
    assert_eq!(parts.menu_counts().base_kicks, (2, 3));
    parts.set_base_kicks(2);
    assert_eq!(parts.menu_counts().base_kicks, (1, 2));
    assert_eq!(kind_at(&parts, tick, KICK), None, "the latest pin went");
}

#[test]
fn generate_on_a_range_takes_the_count_most_bars_have() {
    let (mut parts, mut rng) = worked();
    parts.set_bars(3);
    let tick = free_eighth(&parts, 2);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    assert_eq!(parts.menu_counts().base_kicks, (2, 3));
    parts.generate_base_kicks(&mut rng);
    assert_eq!(parts.menu_counts().base_kicks, (2, 2));

    parts.set_bars(2);
    let tick = free_eighth(&parts, 1);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    parts.generate_base_kicks(&mut rng);
    assert_eq!(parts.base_kicks, 3, "a tie takes the higher");
}

#[test]
fn the_menus_show_each_parts_own_count_and_the_edits() {
    let (mut parts, mut rng) = worked();
    parts.set_ghost_random_count(5);
    parts.random(RandomPart::Ghosts, RandomStep::Fresh, &mut rng);
    let tick = free_sixteenth(&parts, 0);
    parts.set_note(tick, SNARE, Some(HitKind::Ghost));
    let counts = parts.menu_counts();
    assert_eq!((counts.ghosts, counts.ghost_random), (2, 6));
    assert_eq!(counts.kick_random, 4, "kick Random off: its own count");
    assert!(!parts.edited(HI_HAT));
    parts.set_note(6, HI_HAT, None);
    assert!(parts.edited(HI_HAT) && !parts.edited(SNARE));
}

#[test]
fn clearing_the_sixteenths_leaves_the_eighths_alone() {
    let (mut parts, _) = worked();
    parts.set_pulse(NoteValue::Sixteenth);
    let tick = free_sixteenth(&parts, 1);
    parts.set_note(tick, KICK, Some(HitKind::Normal));
    let eighths: Vec<Hit> = hits(&parts)
        .into_iter()
        .filter(|h| h.tick % 6 == 0)
        .collect();
    assert!(hits(&parts).iter().any(|h| h.tick % 6 != 0));

    parts.clear_sixteenths();
    assert_eq!(hits(&parts), eighths);
}
