use dpg_engine::Engine;

use super::*;
use crate::command::Command;
use crate::kit_folder::KitFolder;
use crate::names::{InstrumentName, PresetName};
use crate::test_util::{TempDir, apply, session, wav};
use crate::user_kit::Samples;

#[test]
fn a_new_session_plays_the_rock_kit() {
    let (session, _engine) = session(1);
    assert_eq!(session.snapshot().kit, KitView::Preset(PresetName::Rock));
    assert_eq!(session.kit().rate(), 48_000);
    for instrument in Instrument::ALL {
        assert!(session.kit().sound(instrument).is_some(), "{instrument:?}");
    }
}

#[test]
fn one_choice_changes_the_whole_kit() {
    let (mut session, _engine) = session(1);
    let s = apply(
        &mut session,
        &[Command::SoundPreset {
            preset: PresetName::Electro,
        }],
    );
    assert_eq!(s.kit, KitView::Preset(PresetName::Electro));
    for instrument in Instrument::ALL {
        let expected = dpg_samples::preset_sound(dpg_samples::Preset::Electro, instrument, 48_000);
        assert_eq!(
            session.kit().sound(instrument),
            Some(&expected),
            "{instrument:?}"
        );
    }
}

/// A session keeping its kits in `dir`.
fn session_in(dir: &TempDir) -> (Session, Engine) {
    let (mut session, engine) = session(1);
    session.set_kit_folder(KitFolder::new(dir.path()));
    (session, engine)
}

fn wav_sample(name: &str, hz: f32) -> Sample {
    Sample::new(name, wav(hz))
}

#[test]
fn a_new_kit_starts_as_the_preset_playing_and_plays_each_file_at_once() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let s = apply(
        &mut session,
        &[
            Command::SoundPreset {
                preset: PresetName::Jazz,
            },
            Command::NewKit,
        ],
    );
    let editor = s.editor.unwrap();
    assert_eq!(editor.fill, PresetName::Jazz);
    assert_eq!(editor.editing, None);
    let jazz = session.kit().clone();
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    assert_ne!(
        session.kit().sound(Instrument::Snare),
        jazz.sound(Instrument::Snare)
    );
    assert_eq!(
        session.kit().sound(Instrument::Kick),
        jazz.sound(Instrument::Kick)
    );
    let s = session.snapshot();
    assert_eq!(s.editor.unwrap().snare.normal.as_deref(), Some("snare.wav"));
    assert_eq!(
        s.kit,
        KitView::Preset(PresetName::Jazz),
        "not chosen until saved"
    );
}

#[test]
fn cancel_goes_back_to_the_kit_from_before() {
    let (mut session, _engine) = session(1);
    let rock = session.kit().clone();
    apply(&mut session, &[Command::NewKit]);
    session.set_sample(
        Instrument::Kick,
        Layer::Normal,
        wav_sample("kick.wav", 60.0),
    );
    let s = apply(&mut session, &[Command::CancelKit]);
    assert_eq!(s.editor, None);
    assert_eq!(session.kit(), &rock);
}

#[test]
fn a_file_that_wont_load_leaves_the_kit_and_says_why() {
    let (mut session, _engine) = session(1);
    apply(&mut session, &[Command::NewKit]);
    let before = session.kit().clone();
    session.set_sample(
        Instrument::HiHat,
        Layer::Normal,
        Sample::new("notes.txt", b"not audio".to_vec()),
    );
    session.set_sample(Instrument::Crash, Layer::Ghost, wav_sample("g.wav", 300.0));
    assert_eq!(session.snapshot().kit_error, Some(KitError::NeedsNormal));
    session.set_sample(
        Instrument::HiHat,
        Layer::Normal,
        Sample::new("notes.txt", b"not audio".to_vec()),
    );
    let s = session.snapshot();
    assert!(
        matches!(
            &s.kit_error,
            Some(KitError::Load {
                instrument: InstrumentName::HiHat,
                ..
            })
        ),
        "{:?}",
        s.kit_error
    );
    assert_eq!(s.editor.unwrap().hi_hat, (&Samples::default()).into());
    assert_eq!(session.kit(), &before);
    let s = apply(&mut session, &[Command::Metronome]);
    assert_eq!(s.kit_error, None, "the next command clears it");
}

#[test]
fn the_fill_changes_only_instruments_without_a_file() {
    let (mut session, _engine) = session(1);
    apply(&mut session, &[Command::NewKit]);
    session.set_sample(
        Instrument::Kick,
        Layer::Normal,
        wav_sample("kick.wav", 60.0),
    );
    let kick = session.kit().sound(Instrument::Kick).cloned();
    apply(
        &mut session,
        &[Command::KitFill {
            preset: PresetName::Metal,
        }],
    );
    assert_eq!(session.kit().sound(Instrument::Kick).cloned(), kick);
    assert_eq!(
        session.kit().sound(Instrument::Snare),
        Some(&dpg_samples::preset_sound(
            Preset::Metal,
            Instrument::Snare,
            48_000
        ))
    );
    let s = apply(
        &mut session,
        &[Command::ClearSample {
            instrument: InstrumentName::Kick,
            layer: Layer::Normal,
        }],
    );
    assert_eq!(s.editor.unwrap().kick.normal, None);
    assert_eq!(
        session.kit().sound(Instrument::Kick),
        Some(&dpg_samples::preset_sound(
            Preset::Metal,
            Instrument::Kick,
            48_000
        ))
    );
}

#[test]
fn a_saved_kit_is_listed_chosen_and_plays_again_after_a_preset() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    apply(&mut session, &[Command::NewKit]);
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    let mine = session.kit().clone();
    let s = apply(&mut session, &[Command::SaveKit { name: " ".into() }]);
    assert_eq!(s.kit_error, Some(KitError::NoName));
    assert!(s.editor.is_some(), "still open");
    let s = apply(
        &mut session,
        &[Command::SaveKit {
            name: " Studio ".into(),
        }],
    );
    assert_eq!(s.editor, None);
    let id = s.kits[0].id;
    assert_eq!(s.kits[0].name, "Studio");
    assert_eq!(s.kit, KitView::Saved(id));
    assert_eq!(session.kit(), &mine, "saving keeps it playing");
    apply(
        &mut session,
        &[
            Command::SoundPreset {
                preset: PresetName::Metal,
            },
            Command::SoundKit { id },
        ],
    );
    assert_eq!(session.kit(), &mine);
    let (_engine2, remote) = Engine::new(44_100);
    session.reconnect(remote);
    assert_eq!(session.kit().rate(), 44_100, "made again from its files");
    assert_ne!(
        session.kit().sound(Instrument::Snare),
        Some(&dpg_samples::preset_sound(
            Preset::Rock,
            Instrument::Snare,
            44_100
        ))
    );
}

#[test]
fn editing_a_saved_kit_saves_it_in_place() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    apply(&mut session, &[Command::NewKit]);
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    let s = apply(&mut session, &[Command::SaveKit { name: "A".into() }]);
    let id = s.kits[0].id;
    let s = apply(&mut session, &[Command::EditKit { id }]);
    let editor = s.editor.unwrap();
    assert_eq!((editor.editing, editor.name.as_str()), (Some(id), "A"));
    assert_eq!(editor.snare.normal.as_deref(), Some("snare.wav"));
    session.set_sample(
        Instrument::Snare,
        Layer::Ghost,
        wav_sample("ghost.wav", 300.0),
    );
    let s = apply(&mut session, &[Command::SaveKit { name: "B".into() }]);
    assert_eq!(s.kits.len(), 1);
    assert_eq!((s.kits[0].id, s.kits[0].name.as_str()), (id, "B"));
    let saved = KitFolder::new(dir.path()).load(id).unwrap();
    assert!(saved.samples(Instrument::Snare).ghost.is_some());
}

#[test]
fn deleting_the_kit_playing_falls_back_to_its_preset() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    apply(
        &mut session,
        &[
            Command::SoundPreset {
                preset: PresetName::Electro,
            },
            Command::NewKit,
        ],
    );
    session.set_sample(
        Instrument::Kick,
        Layer::Normal,
        wav_sample("kick.wav", 60.0),
    );
    let s = apply(&mut session, &[Command::SaveKit { name: "A".into() }]);
    let id = s.kits[0].id;
    let s = apply(&mut session, &[Command::DeleteKit { id }]);
    assert_eq!(s.kits, []);
    assert_eq!(s.kit, KitView::Preset(PresetName::Electro));
    assert_eq!(
        session.kit().sound(Instrument::Kick),
        Some(&dpg_samples::preset_sound(
            Preset::Electro,
            Instrument::Kick,
            48_000
        ))
    );
    let s = apply(&mut session, &[Command::SoundKit { id }]);
    assert!(matches!(s.kit_error, Some(KitError::Storage { .. })));
}

#[test]
fn without_a_folder_a_kit_plays_but_isnt_saved() {
    let (mut session, _engine) = session(1);
    apply(&mut session, &[Command::NewKit]);
    let s = apply(&mut session, &[Command::SaveKit { name: "A".into() }]);
    assert!(matches!(s.kit_error, Some(KitError::Storage { .. })));
    assert!(s.editor.is_some());
}
