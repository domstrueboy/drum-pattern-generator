use dpg_engine::Engine;

use super::*;
use crate::command::Command;
use crate::kit_folder::KitFolder;
use crate::names::{InstrumentName, PresetName};
use crate::preset_edits::PresetEdits;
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

/// A session keeping its kits and its presets' edits in `dir`.
fn session_in(dir: &TempDir) -> (Session, Engine) {
    let (mut session, engine) = session(1);
    session.set_kit_folder(kits(dir));
    session.set_preset_edits(presets(dir));
    (session, engine)
}

fn kits(dir: &TempDir) -> KitFolder {
    KitFolder::new(dir.path().join("kits"))
}

fn presets(dir: &TempDir) -> PresetEdits {
    PresetEdits::new(dir.path().join("presets"))
}

fn wav_sample(name: &str, hz: f32) -> Sample {
    Sample::new(name, wav(hz))
}

/// The kit playing, copied as `name`; its id.
fn copy(session: &mut Session, name: &str) -> u32 {
    let s = apply(session, &[Command::CopyKit { name: name.into() }]);
    assert_eq!(s.kit_error, None);
    match s.kit {
        KitView::Saved(id) => id,
        KitView::Preset(_) => panic!("the copy isn't playing"),
    }
}

#[test]
fn copying_a_preset_saves_a_kit_that_sounds_the_same_and_plays() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    apply(
        &mut session,
        &[Command::SoundPreset {
            preset: PresetName::Jazz,
        }],
    );
    let jazz = session.kit().clone();
    let id = copy(&mut session, " Jazz 2 ");
    let s = session.snapshot();
    assert_eq!(s.kits[0].id, id);
    assert_eq!(s.kits[0].name, "Jazz 2");
    let files = s.files;
    assert_eq!(files.fill, PresetName::Jazz);
    assert_eq!(files.snare, (&Samples::default()).into());
    assert_eq!(session.kit(), &jazz);
}

#[test]
fn a_picked_file_plays_and_is_kept_at_once() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let id = copy(&mut session, "Rock 2");
    let rock = session.kit().clone();
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    assert_ne!(
        session.kit().sound(Instrument::Snare),
        rock.sound(Instrument::Snare)
    );
    assert_eq!(
        session.kit().sound(Instrument::Kick),
        rock.sound(Instrument::Kick)
    );
    let files = session.snapshot().files;
    assert_eq!(files.snare.normal.as_deref(), Some("snare.wav"));
    let saved = kits(&dir).load(id).unwrap();
    assert!(saved.samples(Instrument::Snare).normal.is_some());
}

#[test]
fn a_file_picked_while_a_preset_plays_edits_the_preset() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let rock = session.kit().clone();
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    let edited = session.kit().clone();
    assert_ne!(
        edited.sound(Instrument::Snare),
        rock.sound(Instrument::Snare)
    );
    let s = session.snapshot();
    assert_eq!(s.kit, KitView::Preset(PresetName::Rock), "still the preset");
    assert_eq!(s.kits, [], "no kit saved");
    assert_eq!(s.edited_presets, [PresetName::Rock]);
    assert_eq!(s.files.fill, PresetName::Rock);
    assert_eq!(s.files.snare.normal.as_deref(), Some("snare.wav"));
    let s = apply(
        &mut session,
        &[
            Command::SoundPreset {
                preset: PresetName::Jazz,
            },
            Command::KitFill {
                preset: PresetName::Metal,
            },
        ],
    );
    assert_eq!(
        s.files.fill,
        PresetName::Jazz,
        "a preset fills its own gaps"
    );
    apply(
        &mut session,
        &[Command::SoundPreset {
            preset: PresetName::Rock,
        }],
    );
    assert_eq!(session.kit(), &edited, "the edits come back with it");
    let (mut later, _engine) = session_in(&dir);
    assert_eq!(later.kit(), &edited, "and at the next launch");
    let s = apply(
        &mut later,
        &[Command::ClearSample {
            instrument: InstrumentName::Snare,
            layer: Layer::Normal,
        }],
    );
    assert_eq!(s.edited_presets, [], "no file left: the factory preset");
    assert_eq!(later.kit(), &rock);
}

#[test]
fn restoring_brings_back_every_preset_and_leaves_saved_kits() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let rock = session.kit().clone();
    session.set_sample(Instrument::Kick, Layer::Normal, wav_sample("k.wav", 60.0));
    let id = copy(&mut session, "Rock 2");
    let mine = session.kit().clone();
    apply(
        &mut session,
        &[Command::SoundPreset {
            preset: PresetName::Metal,
        }],
    );
    session.set_sample(Instrument::Kick, Layer::Normal, wav_sample("k.wav", 70.0));
    apply(
        &mut session,
        &[Command::SoundPreset {
            preset: PresetName::Rock,
        }],
    );
    assert_eq!(
        session.snapshot().edited_presets,
        [PresetName::Rock, PresetName::Metal]
    );
    let s = apply(&mut session, &[Command::RestorePresets]);
    assert_eq!(s.edited_presets, []);
    assert_eq!(s.files.kick.normal, None);
    assert_eq!(session.kit(), &rock, "the preset playing too");
    apply(&mut session, &[Command::SoundKit { id }]);
    assert_eq!(session.kit(), &mine);
}

#[test]
fn without_a_presets_folder_a_preset_takes_no_file() {
    let (mut session, _engine) = session(1);
    let rock = session.kit().clone();
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    let s = session.snapshot();
    assert!(matches!(s.kit_error, Some(KitError::Storage { .. })));
    assert_eq!(session.kit(), &rock);
    assert_eq!(s.files.snare.normal, None);
}

#[test]
fn a_file_that_wont_load_leaves_the_kit_and_says_why() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let id = copy(&mut session, "Rock 2");
    let before = session.kit().clone();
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
    assert_eq!(s.files.hi_hat, (&Samples::default()).into());
    assert_eq!(session.kit(), &before);
    let saved = kits(&dir).load(id).unwrap();
    assert_eq!(saved.samples(Instrument::HiHat), &Samples::default());
    let s = apply(&mut session, &[Command::Metronome]);
    assert_eq!(s.kit_error, None, "the next command clears it");
}

#[test]
fn the_fill_changes_only_instruments_without_a_file() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let id = copy(&mut session, "Rock 2");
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
    assert_eq!(s.files.kick.normal, None);
    assert_eq!(
        session.kit().sound(Instrument::Kick),
        Some(&dpg_samples::preset_sound(
            Preset::Metal,
            Instrument::Kick,
            48_000
        ))
    );
    let saved = kits(&dir).load(id).unwrap();
    assert_eq!(saved.fill, Preset::Metal);
    assert_eq!(saved.samples(Instrument::Kick), &Samples::default());
}

#[test]
fn copying_a_saved_kit_copies_its_files() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let first = copy(&mut session, "A");
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    let mine = session.kit().clone();
    let second = copy(&mut session, "B");
    assert_ne!(first, second);
    assert_eq!(session.kit(), &mine);
    let s = session.snapshot();
    let names: Vec<&str> = s.kits.iter().map(|k| k.name.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
    let saved = kits(&dir).load(second).unwrap();
    assert!(saved.samples(Instrument::Snare).normal.is_some());
}

#[test]
fn a_copy_and_a_rename_need_a_name() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let s = apply(&mut session, &[Command::CopyKit { name: " ".into() }]);
    assert_eq!(s.kit_error, Some(KitError::NoName));
    assert_eq!(s.kits, []);
    let id = copy(&mut session, "A");
    let s = apply(
        &mut session,
        &[Command::RenameKit {
            id,
            name: "".into(),
        }],
    );
    assert_eq!(s.kit_error, Some(KitError::NoName));
    assert_eq!(s.kits[0].name, "A");
}

#[test]
fn a_renamed_kit_keeps_its_name_through_later_changes() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let id = copy(&mut session, "A");
    let s = apply(
        &mut session,
        &[Command::RenameKit {
            id,
            name: " Room ".into(),
        }],
    );
    assert_eq!(s.kits[0].name, "Room");
    session.set_sample(
        Instrument::Kick,
        Layer::Normal,
        wav_sample("kick.wav", 60.0),
    );
    assert_eq!(kits(&dir).load(id).unwrap().name, "Room");
    let s = apply(
        &mut session,
        &[Command::RenameKit {
            id: id + 1,
            name: "Gone".into(),
        }],
    );
    assert!(matches!(s.kit_error, Some(KitError::Storage { .. })));
}

#[test]
fn a_saved_kit_plays_again_after_a_preset_and_at_a_new_rate() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    let id = copy(&mut session, "Studio");
    session.set_sample(
        Instrument::Snare,
        Layer::Normal,
        wav_sample("snare.wav", 200.0),
    );
    let mine = session.kit().clone();
    apply(
        &mut session,
        &[Command::SoundPreset {
            preset: PresetName::Metal,
        }],
    );
    assert_eq!(
        session.kit(),
        &preset_kit(Preset::Metal, 48_000),
        "the preset, none of the kit's files"
    );
    apply(&mut session, &[Command::SoundKit { id }]);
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
fn deleting_the_kit_playing_falls_back_to_its_preset() {
    let dir = TempDir::new();
    let (mut session, _engine) = session_in(&dir);
    apply(
        &mut session,
        &[Command::SoundPreset {
            preset: PresetName::Electro,
        }],
    );
    let id = copy(&mut session, "Electro 2");
    session.set_sample(
        Instrument::Kick,
        Layer::Normal,
        wav_sample("kick.wav", 60.0),
    );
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
fn without_a_folder_no_kit_is_made() {
    let (mut session, _engine) = session(1);
    let s = apply(&mut session, &[Command::CopyKit { name: "A".into() }]);
    assert!(matches!(s.kit_error, Some(KitError::Storage { .. })));
    assert_eq!(s.kit, KitView::Preset(PresetName::Rock));
}
