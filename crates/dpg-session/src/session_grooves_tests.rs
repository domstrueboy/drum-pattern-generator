use dpg_engine::Engine;

use super::*;
use crate::command::Command;
use crate::snapshot::OpenGrooveView;
use crate::test_util::{TempDir, apply, session};

/// A session keeping its grooves in `dir`.
fn session_with_grooves(dir: &TempDir) -> (Session, Engine) {
    let (mut session, engine) = session(1);
    session.set_groove_folder(GrooveFolder::new(dir.path()));
    (session, engine)
}

#[test]
fn a_groove_is_saved_listed_opened_and_deleted() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_with_grooves(&dir);
    let s = apply(&mut session, &[Command::SaveGroove { name: " ".into() }]);
    assert_eq!(s.grooves_error, Some(GroovesError::NoName));
    assert_eq!(s.grooves, []);
    let s = apply(
        &mut session,
        &[
            Command::Bars { count: 2 },
            Command::Bpm { bpm: 87.0 },
            Command::SaveGroove {
                name: " Funk ".into(),
            },
        ],
    );
    assert_eq!(s.grooves_error, None);
    assert_eq!(s.grooves.len(), 1);
    assert_eq!(s.grooves[0].name, "Funk");
    let (id, saved) = (s.grooves[0].id, session.groove().hits);

    let s = apply(
        &mut session,
        &[
            Command::Bars { count: 4 },
            Command::Bpm { bpm: 150.0 },
            Command::StartStop,
            Command::OpenGroove { id },
        ],
    );
    assert_eq!((s.bars, s.bpm), (2, 87.0));
    assert_eq!(session.groove().hits, saved, "the hits as saved");
    assert!(s.playing, "opening doesn't stop it");

    let s = apply(&mut session, &[Command::DeleteGroove { id }]);
    assert_eq!(s.grooves, []);
    let s = apply(&mut session, &[Command::OpenGroove { id }]);
    assert!(matches!(
        s.grooves_error,
        Some(GroovesError::Storage { .. })
    ));
    assert_eq!(s.bars, 2, "a failed open changes nothing");
}

#[test]
fn a_saved_groove_is_listed_in_a_new_session() {
    let dir = TempDir::new();
    let (mut first, _a) = session_with_grooves(&dir);
    apply(&mut first, &[Command::SaveGroove { name: "A".into() }]);
    let (second, _b) = session_with_grooves(&dir);
    assert_eq!(second.snapshot().grooves[0].name, "A");
}

#[test]
fn without_a_folder_a_groove_isnt_saved() {
    let (mut session, _engine) = session(1);
    let s = apply(&mut session, &[Command::SaveGroove { name: "A".into() }]);
    assert!(matches!(
        s.grooves_error,
        Some(GroovesError::Storage { .. })
    ));
}

#[test]
fn the_open_groove_says_whether_it_changed_since_saved() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_with_grooves(&dir);
    assert_eq!(session.snapshot().open_groove, None, "nothing saved yet");
    let s = apply(
        &mut session,
        &[
            Command::Bpm { bpm: 87.0 },
            Command::SaveGroove { name: "A".into() },
        ],
    );
    let id = s.grooves[0].id;
    assert_eq!(s.open_groove, Some(OpenGrooveView { id, changed: false }));

    let s = apply(&mut session, &[Command::Bpm { bpm: 90.0 }]);
    assert_eq!(s.open_groove, Some(OpenGrooveView { id, changed: true }));
    let s = apply(&mut session, &[Command::Bpm { bpm: 87.0 }]);
    assert!(!s.open_groove.unwrap().changed, "back as saved");

    let s = apply(
        &mut session,
        &[Command::Bars { count: 3 }, Command::SaveGrooveOver { id }],
    );
    assert_eq!(s.open_groove, Some(OpenGrooveView { id, changed: false }));
    assert_eq!(s.grooves.len(), 1, "saved over, not as a new one");
    assert_eq!(s.grooves[0].name, "A");

    let s = apply(
        &mut session,
        &[Command::Bars { count: 1 }, Command::OpenGroove { id }],
    );
    assert_eq!(s.bars, 3, "opens as saved over");
    assert_eq!(s.open_groove, Some(OpenGrooveView { id, changed: false }));
}

#[test]
fn saving_as_new_opens_the_new_one_and_deleting_it_leaves_none_open() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_with_grooves(&dir);
    let s = apply(
        &mut session,
        &[
            Command::SaveGroove { name: "A".into() },
            Command::Bpm { bpm: 140.0 },
            Command::SaveGroove { name: "B".into() },
        ],
    );
    let (a, b) = (s.grooves[0].id, s.grooves[1].id);
    assert_eq!(s.open_groove.map(|o| o.id), Some(b));

    let s = apply(&mut session, &[Command::DeleteGroove { id: a }]);
    assert_eq!(s.open_groove.map(|o| o.id), Some(b), "another one deleted");
    let s = apply(&mut session, &[Command::DeleteGroove { id: b }]);
    assert_eq!(s.open_groove, None);
}

#[test]
fn saving_over_a_groove_thats_gone_says_so() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_with_grooves(&dir);
    let s = apply(&mut session, &[Command::SaveGrooveOver { id: 7 }]);
    assert!(matches!(
        s.grooves_error,
        Some(GroovesError::Storage { .. })
    ));
    assert_eq!((s.grooves.len(), s.open_groove), (0, None));
}
