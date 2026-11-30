use super::*;

/// 120 BPM at 12 ticks a beat.
const SPEED: f64 = 24.0;

#[test]
fn stopped_shows_nothing() {
    let mut glide = Glide::default();
    assert_eq!(glide.at(None, 0.0, SPEED), None);
}

#[test]
fn a_new_report_is_shown_as_it_is() {
    let mut glide = Glide::default();
    assert_eq!(glide.at(Some(5.0), 1.0, SPEED), Some(5.0));
    assert_eq!(glide.at(Some(6.0), 1.04, SPEED), Some(6.0));
}

#[test]
fn between_reports_it_runs_on_at_the_tempo() {
    let mut glide = Glide::default();
    glide.at(Some(5.0), 1.0, SPEED);
    assert_eq!(
        glide.at(Some(5.0), 1.0625, SPEED),
        Some(5.0 + 0.0625 * SPEED)
    );
}

#[test]
fn a_stalled_engine_stops_the_line() {
    let mut glide = Glide::default();
    glide.at(Some(5.0), 1.0, SPEED);
    let far = 5.0 + MAX_GLIDE * SPEED;
    assert_eq!(glide.at(Some(5.0), 1.5, SPEED), Some(far));
    assert_eq!(glide.at(Some(5.0), 9.0, SPEED), Some(far));
}

#[test]
fn a_late_report_never_pulls_the_line_back() {
    let mut glide = Glide::default();
    glide.at(Some(5.0), 1.0, SPEED);
    let ahead = glide.at(Some(5.0), 1.08, SPEED).unwrap();
    assert_eq!(glide.at(Some(6.0), 1.09, SPEED), Some(ahead));
}

#[test]
fn start_again_begins_from_the_new_report() {
    let mut glide = Glide::default();
    glide.at(Some(90.0), 1.0, SPEED);
    glide.at(None, 2.0, SPEED);
    assert_eq!(glide.at(Some(0.0), 3.0, SPEED), Some(0.0));
}

#[test]
fn a_start_after_an_unseen_stop_begins_again() {
    let mut glide = Glide::default();
    glide.at(Some(90.0), 1.0, SPEED);
    glide.at(Some(90.0), 1.05, SPEED);
    assert_eq!(glide.at(Some(2.0), 3.0, SPEED), Some(2.0));
    assert_eq!(glide.at(Some(3.0), 3.04, SPEED), Some(3.0));
}

#[test]
fn laps_take_turns_one_a_pass() {
    let at = |tick, lap| Playhead {
        lap,
        tick,
        ..Playhead::default()
    };
    assert_eq!(locate(10.5, 48, 3), at(10.5, 0));
    assert_eq!(locate(48.0, 48, 3), at(0.0, 1));
    assert_eq!(locate(3.0 * 48.0 + 1.0, 48, 3), at(1.0, 0));
}

/// One bar of 4/4: an accented snare on 2, a ghost just after, a kick on 3.
fn bar() -> Pattern {
    let mut p = Pattern::new(drum_patterns::TimeSignature::FOUR_FOUR, 1).unwrap();
    for (tick, instrument, kind) in [
        (12, Instrument::Snare, HitKind::Accent),
        (14, Instrument::Snare, HitKind::Ghost),
        (24, Instrument::Kick, HitKind::Normal),
    ] {
        p.set(drum_patterns::Hit {
            tick,
            instrument,
            kind,
        })
        .unwrap();
    }
    p
}

const ALL_HEARD: [f32; CHANNELS] = [1.0; CHANNELS];

fn lit_at(tick: f64, gains: &[f32; CHANNELS]) -> Lit {
    lights(&[bar()], tick, SPEED, None, CrashRule::Once, gains)
}

#[test]
fn a_hit_lights_its_drum_by_how_hard_it_is_then_fades() {
    let lit = lit_at(12.0, &ALL_HEARD);
    assert_eq!((lit.snare, lit.kick, lit.hi_hat), (1.0, 0.0, 0.0));
    assert_eq!(lit_at(24.0, &ALL_HEARD).kick, 0.75);
    // The window is 3.6 ticks at 120 BPM: half of it later, half as bright.
    assert!((lit_at(25.8, &ALL_HEARD).kick - 0.375).abs() < 1e-6);
    assert_eq!(lit_at(28.0, &ALL_HEARD).kick, 0.0);
}

#[test]
fn a_ghost_never_dims_a_brighter_hit_still_fading() {
    // The accent 2 ticks back still shows 1 - 2/3.6, more than a ghost's 0.4.
    let accent = (1.0 - 2.0 / 3.6) as f32;
    assert!((lit_at(14.0, &ALL_HEARD).snare - accent).abs() < 1e-6);
}

#[test]
fn the_crash_rule_lights_the_crash_and_a_silenced_drum_stays_dark() {
    assert_eq!(lit_at(0.0, &ALL_HEARD).crash, 1.0);
    let mut gains = ALL_HEARD;
    gains[Channel::Kick.index()] = 0.0;
    assert_eq!(lit_at(24.0, &gains).kick, 0.0);
    let skipped = lights(
        &[bar()],
        48.0 + 24.0,
        SPEED,
        BarSkip::new(1, 1),
        CrashRule::Once,
        &ALL_HEARD,
    );
    assert_eq!(skipped, Lit::default(), "a silent bar lights nothing");
}

#[test]
fn tap_tempo_blinks_bright_on_beats_and_dim_between() {
    let four = drum_patterns::TimeSignature::FOUR_FOUR;
    let at = |tick, sub| blink(tick, SPEED, four, sub);
    assert_eq!(at(0.0, Subdivision::Quarter), 1.0);
    assert_eq!(at(12.0, Subdivision::Eighth), 1.0);
    assert_eq!(at(6.0, Subdivision::Eighth), 0.4);
    assert_eq!(at(6.0, Subdivision::Quarter), 0.0, "no 8ths chosen");
    // Half the 3.6-tick window after a beat, half as bright.
    assert!((at(13.8, Subdivision::Quarter) - 0.5).abs() < 1e-6);
}
