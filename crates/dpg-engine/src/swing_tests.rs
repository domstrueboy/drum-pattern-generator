use super::*;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn straight_moves_nothing() {
    let swing = Swing::default();
    assert!(swing.is_straight());
    assert!((0..96).all(|t| swing.played(t) == t as f64));
}

#[test]
fn the_triplet_puts_the_and_on_the_third_of_three() {
    let swing = Swing::new(TRIPLET, STRAIGHT);
    // A quarter is 12 ticks; its 8th triplets fall on 4 and 8.
    assert!(near(swing.played(6), 8.0), "the и");
    assert!(near(swing.played(3), 4.0), "e, in proportion");
    assert!(near(swing.played(9), 10.0), "a, in proportion");
    assert!(
        near(swing.played(12), 12.0) && near(swing.played(0), 0.0),
        "beats stay"
    );
    assert!(near(swing.played(18), 20.0), "every quarter alike");
}

#[test]
fn the_end_puts_the_and_on_the_last_sixteenth() {
    let swing = Swing::new(DOTTED, STRAIGHT);
    assert!(near(swing.played(6), 9.0));
}

#[test]
fn sixteenths_swing_within_their_8th_and_the_8ths_stay() {
    let swing = Swing::new(STRAIGHT, TRIPLET);
    assert!(near(swing.played(3), 4.0));
    assert!(near(swing.played(6), 6.0));
    assert!(near(swing.played(9), 10.0));
}

#[test]
fn both_swing_together_in_order() {
    let swing = Swing::new(TRIPLET, TRIPLET);
    let played: Vec<f64> = (0..=12).step_by(3).map(|t| swing.played(t)).collect();
    assert!(near(played[1], 16.0 / 3.0), "{played:?}");
    assert!(near(played[2], 8.0), "the и where 8ths put it");
    assert!(played.windows(2).all(|w| w[0] < w[1]), "{played:?}");
}

#[test]
fn triplets_stay_even() {
    let swing = Swing::new(DOTTED, DOTTED);
    for tick in [2, 4, 8, 10, 16, 20] {
        assert_eq!(swing.played(tick), tick as f64);
    }
}

#[test]
fn heard_undoes_played() {
    for swing in [
        Swing::new(TRIPLET, STRAIGHT),
        Swing::new(STRAIGHT, DOTTED),
        Swing::new(0.6, 0.7),
    ] {
        for tick in (0..96).step_by(3) {
            let back = swing.heard(swing.played(tick));
            assert!(near(back, tick as f64), "{swing:?} {tick}: {back}");
        }
    }
}

#[test]
fn a_place_out_of_range_is_kept_in_it() {
    let swing = Swing::new(0.9, f32::NAN);
    assert_eq!((swing.eighths(), swing.sixteenths()), (DOTTED, STRAIGHT));
    assert_eq!(Swing::new(0.1, 0.6).eighths(), STRAIGHT);
    let swing = Swing::new(TRIPLET, 0.6);
    assert_eq!(Swing::unpack(swing.pack()), swing);
}

#[test]
fn the_eighths_move_every_16th_off_the_beat_the_sixteenths_only_the_between() {
    let eighths: Vec<u64> = (0..12).filter(|&t| Swing::moves_with_eighths(t)).collect();
    let sixteenths: Vec<u64> = (0..12)
        .filter(|&t| Swing::moves_with_sixteenths(t))
        .collect();
    assert_eq!(eighths, [3, 6, 9], "triplets at 4 and 8 never move");
    assert_eq!(sixteenths, [3, 9]);
    assert!(!Swing::moves_with_eighths(48) && Swing::moves_with_sixteenths(51));
}
