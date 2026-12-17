use dpg_engine::Engine;
use drum_patterns::Instrument;

use super::*;
use crate::command::{Command, SwingNotes};
use crate::parts::{RandomPart, RandomStep};
use crate::session::Session;
use crate::test_util::{as_version_1, session};

/// A groove with something in every part: two bars of 16ths, Random
/// accents, ghost notes two levels up then Random, extra kicks, a tempo,
/// Bar skip, a crash and a swing.
fn worked_groove() -> (Session, Engine) {
    let (mut s, engine) = session(1);
    for command in [
        Command::Bars { count: 2 },
        Command::Pulse {
            value: PulseName::Sixteenth,
        },
        Command::Accents { count: 2 },
        Command::Random {
            part: RandomPart::Accents,
            step: RandomStep::Fresh,
        },
        Command::Ghosts { count: 3 },
        Command::GenerateGhosts,
        Command::GhostRandomCount { count: 5 },
        Command::Random {
            part: RandomPart::Ghosts,
            step: RandomStep::Fresh,
        },
        Command::ExtraKicks { count: 1 },
        Command::Bpm { bpm: 93.0 },
        Command::BarSkip { play: 2, skip: 1 },
        Command::Crash {
            rule: CrashName::Every(8),
        },
        Command::Swing {
            notes: SwingNotes::Eighths,
            place: dpg_engine::TRIPLET,
        },
    ] {
        s.apply(command, 0.0);
    }
    (s, engine)
}

#[test]
fn a_saved_groove_opens_as_it_was_in_another_session() {
    let (saved, _a) = worked_groove();
    let file = GrooveFile::from_json(&saved.groove().to_json()).unwrap();
    let (mut other, _b) = session(99);
    other.open_groove(&file).unwrap();
    assert_eq!(other.groove(), saved.groove());
    let (a, b) = (saved.snapshot(), other.snapshot());
    assert_eq!(b.notation, a.notation);
    assert_eq!(
        (b.bpm, b.bars, b.bar_skip, b.crash),
        (93.0, 2, a.bar_skip, a.crash)
    );
    assert_eq!(b.swing, a.swing);
    assert_eq!(b.swing.eighths, dpg_engine::TRIPLET);
    assert_eq!(b.snare.ghost_level, 2);
    assert_eq!(b.snare.accent_random, a.snare.accent_random);
    assert_eq!(b.snare.ghost_random, a.snare.ghost_random);
    assert_eq!(b.snare.ghost_random_count, 5);
}

#[test]
fn a_version_2_file_from_before_snare_random_opens_with_it_off() {
    let (saved, _a) = worked_groove();
    let mut json: Value = serde_json::from_str(&saved.groove().to_json()).unwrap();
    let parts = json["parts"].as_object_mut().unwrap();
    for field in [
        "accentRandom",
        "accentVariants",
        "ghostSeed",
        "ghostRandomCount",
        "ghostRandom",
        "ghostVariants",
        "kickRandomCount",
        "kickRandom",
        "kickVariants",
    ] {
        parts.remove(field).unwrap();
    }
    parts.insert("ghostSet".into(), json!([7, 4, 1]));
    let file = GrooveFile::from_json(&json.to_string()).unwrap();
    let (mut other, _b) = session(5);
    other.open_groove(&file).unwrap();
    let s = other.snapshot();
    assert_eq!(other.groove().hits, saved.groove().hits);
    assert!(!s.snare.accent_random.on && !s.snare.ghost_random.on);
    assert_eq!(s.snare.ghost_random_count, crate::parts::GHOST_RANDOM_COUNT);
    assert!(!s.kick.random.on);
}

#[test]
fn kick_random_is_saved_and_opened() {
    let (mut saved, _a) = worked_groove();
    for command in [
        Command::KickRandomCount { count: 7 },
        Command::Random {
            part: RandomPart::Kicks,
            step: RandomStep::Fresh,
        },
    ] {
        saved.apply(command, 0.0);
    }
    let file = GrooveFile::from_json(&saved.groove().to_json()).unwrap();
    let (mut other, _b) = session(6);
    other.open_groove(&file).unwrap();
    assert_eq!(other.groove(), saved.groove());
    assert_eq!(other.snapshot().kick, saved.snapshot().kick);
}

#[test]
fn the_hits_come_from_the_file_not_from_the_seeds() {
    let (saved, _a) = worked_groove();
    let mut file = saved.groove();
    // Seeds that would build other hits - as a later `rand` might.
    file.parts.snare_seed ^= 0xdead_beef;
    file.parts.base_kick_seed ^= 0xdead_beef;
    let (mut other, _b) = session(2);
    other.open_groove(&file).unwrap();
    assert_eq!(other.groove().hits, saved.groove().hits);
}

#[test]
fn a_version_1_file_opens_with_its_first_lap_and_its_variants_heard() {
    let (saved, _a) = worked_groove();
    let mut json = serde_json::to_value(saved.groove()).unwrap();
    as_version_1(&mut json, 11, serde_json::json!([]));
    let file = GrooveFile::from_json(&json.to_string()).unwrap();
    assert_eq!(file.version, GROOVE_VERSION);
    assert_eq!(file.hits, saved.groove().hits, "the first lap");
    // Version 1's seeds for the set (11, 4), worked out once.
    let seeds = vec![
        11_400_714_819_323_198_494,
        4_354_685_564_936_845_345,
        15_755_400_384_260_043_828,
        8_709_371_129_873_690_719,
    ];
    assert_eq!(
        file.parts.hi_hat_variants,
        RandomFile { seeds, index: 2 },
        "each variant at its exact seed, the third still playing"
    );
    let (mut other, _b) = session(4);
    other.open_groove(&file).unwrap();
    assert_eq!(other.groove().hits, saved.groove().hits);
    let hi_hat = other.snapshot().hi_hat;
    assert_eq!((hi_hat.random.heard, hi_hat.random.index), (4, 2));
}

#[test]
fn a_version_1_set_out_of_range_is_refused() {
    let (saved, _a) = worked_groove();
    let mut json = serde_json::to_value(saved.groove()).unwrap();
    as_version_1(&mut json, 11, serde_json::json!([]));
    json["parts"]["hiHatSet"] = serde_json::json!([11, 4, 4]);
    assert_eq!(
        GrooveFile::from_json(&json.to_string()),
        Err(GrooveError::Invalid("hi-hat variants"))
    );
}

/// [`worked_groove`] with a ghost note tapped in, a hi-hat tapped away
/// and the snare's first main hit made an accent.
fn tapped_groove() -> (Session, Engine) {
    let (mut s, engine) = worked_groove();
    let free = (0..96)
        .step_by(3)
        .find(|&t| t % 6 != 0 && s.pattern.get(t, Instrument::Snare).is_none())
        .unwrap();
    for (instrument, tick, kind) in [
        (InstrumentName::Snare, free, Some(KindName::Ghost)),
        (InstrumentName::HiHat, 0, None),
        (InstrumentName::Snare, 12, Some(KindName::Accent)),
    ] {
        s.apply(
            Command::Note {
                instrument,
                tick,
                kind,
            },
            0.0,
        );
    }
    (s, engine)
}

#[test]
fn notes_set_by_hand_are_saved_and_opened() {
    let (saved, _a) = tapped_groove();
    let json = saved.groove().to_json();
    assert!(json.contains("\"taps\""));
    let file = GrooveFile::from_json(&json).unwrap();
    let (mut other, _b) = session(99);
    other.open_groove(&file).unwrap();
    assert_eq!(other.groove(), saved.groove());
    assert_eq!(other.parts.taps, saved.parts.taps);
    assert_eq!(other.parts.build(), saved.parts.build());
}

#[test]
fn a_straight_groove_writes_no_swing_and_one_without_it_opens_straight() {
    let (straight, _a) = session(1);
    assert!(!straight.groove().to_json().contains("swing"));
    let (mut swung, _b) = worked_groove();
    swung.open_groove(&straight.groove()).unwrap();
    assert!(swung.snapshot().swing == straight.snapshot().swing);
}

#[test]
fn a_swing_out_of_range_is_refused() {
    let (saved, _a) = worked_groove();
    let (mut other, _b) = session(3);
    let mut wild = saved.groove();
    wild.swing.sixteenths = 0.8;
    assert_eq!(other.open_groove(&wild), Err(GrooveError::Invalid("swing")));
    wild.swing.sixteenths = f32::NAN;
    assert_eq!(other.open_groove(&wild), Err(GrooveError::Invalid("swing")));
}

#[test]
fn a_groove_with_nothing_set_by_hand_writes_no_taps() {
    let (saved, _a) = worked_groove();
    assert!(!saved.groove().to_json().contains("taps"));
}

#[test]
fn notes_set_by_hand_past_the_end_are_refused() {
    let (saved, _a) = tapped_groove();
    let (mut other, _b) = session(3);
    let mut late = saved.groove();
    late.parts.taps.edits[0].tick = 96;
    assert_eq!(
        other.open_groove(&late),
        Err(GrooveError::Invalid("notes set by hand"))
    );
    let mut crash = saved.groove();
    crash.parts.taps.edits[0].instrument = InstrumentName::Crash;
    assert!(other.open_groove(&crash).is_err());
    let mut pin = saved.groove();
    pin.parts.taps.ghosts.as_mut().unwrap().on.push(500);
    assert!(other.open_groove(&pin).is_err());
}

#[test]
fn a_bad_file_is_refused_and_changes_nothing() {
    let (saved, _a) = worked_groove();
    let (mut other, _b) = session(3);
    let before = other.groove();

    let mut slow = saved.groove();
    slow.bpm = 0.0;
    assert_eq!(other.open_groove(&slow), Err(GrooveError::Invalid("tempo")));

    let mut late = saved.groove();
    late.hits.push(HitFile {
        tick: 10_000,
        instrument: InstrumentName::Kick,
        kind: KindName::Normal,
    });
    assert_eq!(other.open_groove(&late), Err(GrooveError::Invalid("hit")));

    let mut lost = saved.groove();
    lost.parts.hi_hat_variants.index = 5;
    assert_eq!(
        other.open_groove(&lost),
        Err(GrooveError::Invalid("hi-hat variants"))
    );

    let mut unheard = saved.groove();
    unheard.parts.accent_variants = RandomFile::default();
    assert_eq!(
        other.open_groove(&unheard),
        Err(GrooveError::Invalid("accent variants")),
        "Random on with nothing heard"
    );

    let mut none = saved.groove();
    none.parts.ghost_random_count = 0;
    assert_eq!(
        other.open_groove(&none),
        Err(GrooveError::Invalid("ghost notes Random count"))
    );

    let mut kicks = saved.groove();
    kicks.parts.kick_random = true;
    assert_eq!(
        other.open_groove(&kicks),
        Err(GrooveError::Invalid("kick variants")),
        "Random on with nothing heard"
    );

    let mut hard = saved.groove();
    hard.parts.ghosts.1 = GHOST_LEVELS + 1;
    assert_eq!(
        other.open_groove(&hard),
        Err(GrooveError::Invalid("ghost notes"))
    );
    assert_eq!(other.groove(), before);
}

#[test]
fn a_newer_version_and_broken_json_are_refused() {
    let (saved, _a) = worked_groove();
    let json = saved
        .groove()
        .to_json()
        .replace("\"version\": 2", "\"version\": 9");
    assert_eq!(GrooveFile::from_json(&json), Err(GrooveError::Version(9)));
    assert!(matches!(
        GrooveFile::from_json("{"),
        Err(GrooveError::Unreadable(_))
    ));
}

#[test]
fn a_triplet_groove_opens_on_triplets() {
    let (mut saved, _a) = worked_groove();
    saved.apply(
        Command::Pulse {
            value: PulseName::EighthTriplet,
        },
        0.0,
    );
    let (mut other, _b) = session(99);
    other.open_groove(&saved.groove()).unwrap();
    assert_eq!(other.pattern.grid(), drum_patterns::Grid::Triplet);
    assert_eq!(other.pattern, saved.pattern);
}
