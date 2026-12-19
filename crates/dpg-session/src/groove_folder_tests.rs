use dpg_engine::Engine;

use super::*;
use crate::command::Command;
use crate::session::Session;
use crate::test_util::TempDir;

/// The groove of a session moved off its defaults.
fn groove(bpm: f64) -> GrooveFile {
    let (engine, remote) = Engine::new(48_000);
    let mut session = Session::new(remote, 7);
    session.apply(Command::Bars { count: 2 }, 0.0);
    session.apply(Command::Bpm { bpm }, 0.0);
    drop(engine);
    session.groove()
}

#[test]
fn a_saved_groove_is_listed_and_loads_as_saved() {
    let dir = TempDir::new();
    let grooves = GrooveFolder::new(dir.path().join("grooves"));
    assert_eq!(grooves.list(), [], "no folder yet: none");
    let first = grooves.save("Funk", &groove(95.0)).unwrap();
    let second = grooves.save("Шаффл", &groove(130.0)).unwrap();
    assert_eq!(
        grooves.list(),
        [
            GrooveEntry {
                id: first,
                name: "Funk".into()
            },
            GrooveEntry {
                id: second,
                name: "Шаффл".into()
            },
        ]
    );
    assert_eq!(grooves.load(first).unwrap(), groove(95.0));
    assert_eq!(grooves.load(second).unwrap().bpm, 130.0);
}

#[test]
fn a_groove_saved_over_keeps_its_name_and_id() {
    let dir = TempDir::new();
    let grooves = GrooveFolder::new(dir.path());
    let id = grooves.save("Funk", &groove(95.0)).unwrap();
    grooves.save_over(id, &groove(120.0)).unwrap();
    assert_eq!(
        grooves.list(),
        [GrooveEntry {
            id,
            name: "Funk".into()
        }]
    );
    assert_eq!(grooves.load(id).unwrap(), groove(120.0));
    assert!(
        grooves.save_over(id + 1, &groove(80.0)).is_err(),
        "a groove that isn't there"
    );
    assert_eq!(grooves.list().len(), 1);
}

#[test]
fn a_deleted_groove_is_gone_and_the_rest_keep_their_ids() {
    let dir = TempDir::new();
    let grooves = GrooveFolder::new(dir.path());
    let a = grooves.save("A", &groove(100.0)).unwrap();
    let b = grooves.save("B", &groove(110.0)).unwrap();
    grooves.delete(a).unwrap();
    assert_eq!(grooves.list().iter().map(|g| g.id).collect::<Vec<_>>(), [b]);
    assert!(grooves.load(a).is_err());
    let c = grooves.save("C", &groove(120.0)).unwrap();
    assert!(c > b, "a new id, past the last");
}

#[test]
fn other_files_are_ignored_and_a_damaged_groove_says_so_on_opening() {
    let dir = TempDir::new();
    let grooves = GrooveFolder::new(dir.path());
    let good = grooves.save("Good", &groove(100.0)).unwrap();
    std::fs::write(dir.path().join("notes.txt"), "hello").unwrap();
    std::fs::write(dir.path().join("7.new"), "half written").unwrap();
    std::fs::write(dir.path().join("8.json"), "not json").unwrap();
    std::fs::write(
        dir.path().join("9.json"),
        r#"{"name": "Broken", "groove": {"version": 1}}"#,
    )
    .unwrap();
    let listed: Vec<_> = grooves.list().into_iter().map(|g| g.name).collect();
    assert_eq!(listed, ["Good", "Broken"]);
    assert!(grooves.load(good).is_ok());
    let broken = grooves.load(9).unwrap_err();
    assert_eq!(broken.kind(), io::ErrorKind::InvalidData);
}
