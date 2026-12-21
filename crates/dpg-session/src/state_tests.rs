use dpg_engine::Engine;

use super::*;
use crate::command::{Command, Fader};
use crate::groove_folder::GrooveFolder;
use crate::kit_folder::KitFolder;
use crate::names::{ClickSoundName, PresetName, PulseName};
use crate::session::Session;
use crate::test_util::{TempDir, as_version_1, session, wav};
use crate::user_kit::{Layer, Sample, UserKit};

/// A screen moved away from every default.
fn worked() -> (Session, Engine) {
    let (mut s, engine) = session(1);
    for command in [
        Command::Bars { count: 3 },
        Command::Pulse {
            value: PulseName::Sixteenth,
        },
        Command::Bpm { bpm: 140.0 },
        Command::Metronome,
        Command::Drums,
        Command::Subdivision {
            value: SubdivisionName::Triplet,
        },
        Command::MetronomeSound {
            sound: ClickSoundName::Clave,
        },
        Command::Fader {
            fader: Fader::Instrument(InstrumentName::Snare),
            position: 0.6,
        },
        Command::Fader {
            fader: Fader::Instrument(InstrumentName::Crash),
            position: 0.3,
        },
        Command::Solo {
            instrument: InstrumentName::Kick,
        },
        Command::Mute {
            instrument: InstrumentName::HiHat,
        },
        Command::SoundPreset {
            preset: PresetName::Jazz,
        },
        Command::Theme { theme: Theme::Rose },
        Command::Corners {
            corners: Corners::Square,
        },
        Command::View {
            view: View::Scrolled,
        },
        Command::ScreenOff { on: false },
        Command::Language {
            language: Language::English,
        },
        Command::RotationLock {
            rotation: Some(Rotation::Landscape),
        },
    ] {
        s.apply(command, 0.0);
    }
    (s, engine)
}

#[test]
fn a_launch_comes_back_where_the_last_left_off() {
    let (before, _a) = worked();
    let file = StateFile::from_json(&before.state().to_json()).unwrap();
    let (mut after, _b) = session(42);
    after.restore(&file);
    assert_eq!(after.state(), before.state());
    assert_eq!(after.groove().hits, before.groove().hits);
    let (a, b) = (before.snapshot(), after.snapshot());
    assert_eq!(b.mixer, a.mixer);
    assert_eq!(
        (b.bpm, b.metronome, b.subdivision, b.metronome_sound),
        (
            140.0,
            false,
            SubdivisionName::Triplet,
            ClickSoundName::Clave
        )
    );
    assert!(!b.mixer.drums_on);
    assert_eq!(b.mixer.crash, 0.3, "the Crash's level comes back too");
    assert_eq!(
        (b.kit, b.theme, b.view),
        (a.kit, Theme::Rose, View::Scrolled)
    );
    assert_eq!((b.screen_off, b.language), (false, Language::English));
    assert_eq!(b.corners, Corners::Square);
    assert_eq!(b.rotation_lock, Some(Rotation::Landscape));
    assert!(!b.playing, "a launch never starts playing");
}

#[test]
fn the_open_groove_comes_back_changed_and_a_deleted_one_doesnt() {
    let dir = TempDir::new();
    let (mut before, _a) = session(1);
    before.set_groove_folder(GrooveFolder::new(dir.path()));
    for command in [
        Command::SaveGroove { name: "A".into() },
        Command::Bpm { bpm: 140.0 },
    ] {
        before.apply(command, 0.0);
    }
    let open = before.snapshot().open_groove;
    assert!(open.is_some_and(|o| o.changed));
    let file = StateFile::from_json(&before.state().to_json()).unwrap();

    let (mut after, _b) = session(42);
    after.set_groove_folder(GrooveFolder::new(dir.path()));
    after.restore(&file);
    let s = after.snapshot();
    assert_eq!((s.open_groove, s.bpm), (open, 140.0), "changed, as left");

    after.apply(
        Command::DeleteGroove {
            id: open.unwrap().id,
        },
        0.0,
    );
    let (mut again, _c) = session(42);
    again.set_groove_folder(GrooveFolder::new(dir.path()));
    again.restore(&file);
    let s = again.snapshot();
    assert_eq!(
        (s.open_groove, s.bpm),
        (None, 140.0),
        "the groove comes back"
    );
}

#[test]
fn a_saved_kit_comes_back_and_a_lost_one_leaves_the_preset() {
    let dir = TempDir::new();
    let folder = KitFolder::new(dir.path());
    let mut kit = UserKit::new(dpg_samples::Preset::Rock);
    kit.name = "Mine".into();
    kit.set(
        Instrument::Snare,
        Layer::Normal,
        Some(Sample::new("s.wav", wav(200.0))),
    )
    .unwrap();
    let id = folder.save(None, &kit).unwrap();

    let (mut s, _e) = session(1);
    s.set_kit_folder(folder.clone());
    s.apply(Command::SoundKit { id }, 0.0);
    let state = s.state();
    assert_eq!(state.kit, KitView::Saved(id));

    let (mut back, _f) = session(2);
    back.set_kit_folder(folder.clone());
    back.restore(&state);
    assert_eq!(back.snapshot().kit, KitView::Saved(id));

    folder.delete(id).unwrap();
    let (mut gone, _g) = session(3);
    gone.set_kit_folder(folder);
    gone.restore(&state);
    let s = gone.snapshot();
    assert_eq!(s.kit, KitView::Preset(PresetName::Rock));
    assert_eq!(s.kit_error, None, "a lost kit isn't an error on launch");
}

#[test]
fn a_state_from_the_0_2_0_draft_comes_back() {
    let (before, _a) = worked();
    let mut json: serde_json::Value = serde_json::from_str(&before.state().to_json()).unwrap();
    as_version_1(&mut json["groove"], 3, serde_json::json!([]));
    let file = StateFile::from_json(&json.to_string()).unwrap();
    let (mut after, _b) = session(42);
    after.restore(&file);
    assert_eq!(after.groove().hits, before.groove().hits);
    let (a, b) = (before.snapshot(), after.snapshot());
    assert_eq!((b.hi_hat.random.heard, b.hi_hat.random.index), (4, 2));
    assert_eq!(b.theme, a.theme);
}

#[test]
fn a_state_of_another_version_or_broken_starts_fresh() {
    let (before, _a) = worked();
    let json = before.state().to_json();
    assert!(StateFile::from_json(&json.replacen("\"version\": 1", "\"version\": 9", 1)).is_none());
    assert!(StateFile::from_json("not json").is_none());
}

#[test]
fn a_state_from_before_the_settings_gets_their_defaults() {
    let (before, _a) = worked();
    let mut json: serde_json::Value = serde_json::from_str(&before.state().to_json()).unwrap();
    let object = json.as_object_mut().unwrap();
    object.remove("screenOff");
    object.remove("language");
    object.remove("rotationLock");
    object.remove("corners");
    object["mixer"].as_object_mut().unwrap().remove("drumsOn");
    let file = StateFile::from_json(&json.to_string()).unwrap();
    assert!(file.screen_off);
    assert_eq!(file.language, Language::Phone);
    assert_eq!(file.rotation_lock, Some(Rotation::Portrait));
    assert_eq!(file.corners, Corners::Rounded);
    assert!(file.mixer.drums_on);
}

#[test]
fn corners_keep_the_names_they_were_saved_under() {
    for (corners, saved) in [
        (Corners::Rounded, "round"),
        (Corners::Square, "square"),
        (Corners::Round, "circle"),
    ] {
        assert_eq!(serde_json::to_value(corners).unwrap(), saved);
        let read: Corners = serde_json::from_value(serde_json::json!(saved)).unwrap();
        assert_eq!(read, corners);
    }
}

#[test]
fn a_state_with_a_drums_fader_comes_back_at_the_default() {
    let (before, _a) = worked();
    let mut json: serde_json::Value = serde_json::from_str(&before.state().to_json()).unwrap();
    json["mixer"]["drums"] = serde_json::json!(0.2);
    let file = StateFile::from_json(&json.to_string()).unwrap();
    assert_eq!(file.mixer.unpack().drums, MixSettings::DEFAULT.drums);
}

#[test]
fn a_screen_turning_with_the_phone_comes_back_turning() {
    let (mut before, _a) = worked();
    before.apply(Command::RotationLock { rotation: None }, 0.0);
    let file = StateFile::from_json(&before.state().to_json()).unwrap();
    assert_eq!(file.rotation_lock, None);
}
