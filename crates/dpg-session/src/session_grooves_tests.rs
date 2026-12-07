use dpg_engine::Engine;

use super::*;
use crate::command::Command;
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
