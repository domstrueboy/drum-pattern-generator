use dpg_engine::Engine;

use super::*;
use crate::command::Command;
use crate::session::Session;
use crate::test_util::as_version_1;

fn session(seed: u64) -> (Session, Engine) {
    let (engine, remote) = Engine::new(48_000);
    (Session::new(remote, seed), engine)
}

/// A groove with something in every part: two bars of 16ths, accents,
/// ghost notes two levels up, extra kicks, a tempo, Bar skip and a crash.
fn worked_groove() -> (Session, Engine) {
    let (mut s, engine) = session(1);
    for command in [
        Command::Bars { count: 2 },
        Command::Pulse {
            value: PulseName::Sixteenth,
        },
        Command::Accents { count: 2 },
        Command::Ghosts { count: 3 },
        Command::GenerateGhosts,
        Command::ExtraKicks { count: 1 },
        Command::Bpm { bpm: 93.0 },
        Command::BarSkip { play: 2, skip: 1 },
        Command::Crash {
            rule: CrashName::Every(8),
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
    assert_eq!(b.hits, a.hits);
    assert_eq!(b.notation, a.notation);
    assert_eq!(
        (b.bpm, b.bars, b.bar_skip, b.crash),
        (93.0, 2, a.bar_skip, a.crash)
    );
    assert_eq!(b.snare.ghost_level, 2);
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
    let set = Variants::new(11, 4);
    let seeds: Vec<u64> = (0..4).map(|i| set.seed(i)).collect();
    assert_eq!(
        file.parts.hi_hat_variants,
        HistoryFile { seeds, index: 2 },
        "each variant at its exact seed, the third still playing"
    );
    let (mut other, _b) = session(4);
    other.open_groove(&file).unwrap();
    assert_eq!(other.snapshot().hits, saved.snapshot().hits);
    let hi_hat = other.snapshot().hi_hat;
    assert_eq!((hi_hat.random_heard, hi_hat.random_index), (4, 2));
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
