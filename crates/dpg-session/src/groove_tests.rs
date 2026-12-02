use dpg_engine::Engine;

use super::*;
use crate::command::Command;
use crate::session::Session;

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
    assert_eq!(other.groove().laps, saved.groove().laps);
}

#[test]
fn a_file_of_several_laps_opens_with_the_first() {
    // Saved while a dotted pulse ran on across loops: lap 0 is what plays
    // now that it starts over each loop.
    let (saved, _a) = worked_groove();
    let mut file = saved.groove();
    let mut later = file.laps[0].clone();
    later.retain(|h| h.instrument != InstrumentName::HiHat);
    file.laps.push(later);
    let (mut other, _b) = session(4);
    other.open_groove(&file).unwrap();
    assert_eq!(other.snapshot().hits, saved.snapshot().hits);
    assert_eq!(other.groove().laps.len(), 1);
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
    late.laps[0].push(HitFile {
        tick: 10_000,
        instrument: InstrumentName::Kick,
        kind: KindName::Normal,
    });
    assert_eq!(other.open_groove(&late), Err(GrooveError::Invalid("hit")));

    let mut hard = saved.groove();
    hard.parts.ghosts.1 = GHOST_LEVELS + 1;
    assert_eq!(
        other.open_groove(&hard),
        Err(GrooveError::Invalid("ghost notes"))
    );
    assert_eq!(other.groove(), before);
}

#[test]
fn only_this_version_and_real_json_are_read() {
    let (saved, _a) = worked_groove();
    let json = saved
        .groove()
        .to_json()
        .replace("\"version\": 1", "\"version\": 2");
    assert_eq!(GrooveFile::from_json(&json), Err(GrooveError::Version(2)));
    assert!(matches!(
        GrooveFile::from_json("{"),
        Err(GrooveError::Unreadable(_))
    ));
}
