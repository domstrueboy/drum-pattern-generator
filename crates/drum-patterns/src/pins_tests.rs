use super::*;

#[test]
fn a_tick_tapped_both_in_and_away_stays_a_note() {
    let pins = Pins::new([6, 3, 6], [6, 9, 9]);
    assert_eq!(pins.on(), [3, 6]);
    assert_eq!(pins.off(), [9]);
}

#[test]
fn counts_only_within_the_ticks_asked() {
    let pins = Pins::new([3, 51], [9, 57, 200]);
    assert_eq!(pins.on_in(0..48).collect::<Vec<_>>(), [3]);
    assert_eq!(pins.off_in(48..96), 1);
    assert_eq!(pins.off_in(0..96), 2, "a pin past the end is left out");
}

#[test]
fn a_generator_leaves_every_pin_alone() {
    assert!(Pins::NONE.is_empty());
    assert!(!Pins::NONE.holds(0));
    let pins = Pins::new([3], [5]);
    assert!(pins.holds(3) && pins.holds(5) && !pins.holds(4));
}
