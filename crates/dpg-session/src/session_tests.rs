use dpg_engine::{DEFAULT_BPM, Engine};

use super::*;
use crate::kits::Samples;
use crate::names::{
    ClickSoundName, CrashName, FeelName, HiHatAccentsName, InstrumentName, KindName, PresetName,
    PulseName, SubdivisionName,
};
use crate::parts::{RandomPart, RandomStep};
use crate::test_util::{TempDir, wav};

/// A session over an engine that is never played - the remote's settings
/// are what's under test.
fn session() -> (Session, Engine) {
    let (engine, remote) = Engine::new(48_000);
    (Session::new(remote, 1), engine)
}

fn apply(session: &mut Session, commands: &[Command]) -> Snapshot {
    for command in commands {
        session.apply(command.clone(), 0.0);
    }
    session.snapshot()
}

#[test]
fn a_new_session_starts_as_the_spec_says() {
    let (session, _engine) = session();
    let s = session.snapshot();
    assert!(!s.playing);
    assert_eq!(s.bpm, DEFAULT_BPM);
    assert!(s.metronome, "on, the user's call of 2026-12-02");
    assert!(s.mixer.drums_on);
    assert_eq!(s.subdivision, SubdivisionName::Quarter);
    assert_eq!(s.bars, 1);
    assert_eq!(s.bar_skip, None);
    assert_eq!(s.crash, CrashName::Once);
    assert_eq!(s.theme, Theme::Black);
    assert_eq!(s.hi_hat.pulse, PulseName::Eighth);
    assert_eq!(s.hi_hat.accents, HiHatAccentsName::Beats);
    assert_eq!(s.snare.feel, FeelName::Basic);
}

#[test]
fn the_same_seed_starts_the_same_groove() {
    let (a, _ea) = session();
    let (b, _eb) = session();
    assert_eq!(a.groove().hits, b.groove().hits);
}

#[test]
fn transport_and_tempo() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[Command::StartStop, Command::NudgeBpm { by: 1.0 }],
    );
    assert!(s.playing);
    assert_eq!(s.bpm, DEFAULT_BPM + 1.0);
    let s = apply(
        &mut session,
        &[Command::StartStop, Command::Bpm { bpm: 999.0 }],
    );
    assert!(!s.playing);
    assert_eq!(s.bpm, 300.0);
}

#[test]
fn tap_tempo_uses_the_time_given() {
    let (mut session, _engine) = session();
    for now in [0.0, 0.5, 1.0] {
        session.apply(Command::Tap, now);
    }
    assert_eq!(session.snapshot().bpm, 120.0);
    for now in [10.0, 10.6, 11.2] {
        session.apply(Command::Tap, now);
    }
    assert_eq!(session.snapshot().bpm, 100.0);
}

#[test]
fn metronome_bar_skip_and_crash() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::Metronome,
            Command::Subdivision {
                value: SubdivisionName::Triplet,
            },
            Command::BarSkip { play: 2, skip: 1 },
            Command::Crash {
                rule: CrashName::Every(4),
            },
        ],
    );
    assert!(!s.metronome, "on at first, so a press turns it off");
    assert_eq!(s.subdivision, SubdivisionName::Triplet);
    assert_eq!(s.bar_skip, Some(BarSkipView { play: 2, skip: 1 }));
    assert_eq!(s.crash, CrashName::Every(4));
    let s = apply(
        &mut session,
        &[
            Command::BarSkipOff,
            Command::Crash {
                rule: CrashName::Never,
            },
        ],
    );
    assert_eq!(s.bar_skip, None);
    assert_eq!(s.crash, CrashName::Never);
}

#[test]
fn solo_and_mute_toggle() {
    let (mut session, _engine) = session();
    let snare = InstrumentName::Snare;
    let s = apply(
        &mut session,
        &[
            Command::Solo { instrument: snare },
            Command::Mute { instrument: snare },
        ],
    );
    assert!(s.mixer.snare.solo && s.mixer.snare.mute);
    assert!(!s.mixer.kick.solo);
    let s = apply(&mut session, &[Command::Solo { instrument: snare }]);
    assert!(!s.mixer.snare.solo);
}

#[test]
fn faders_move_their_own_channel() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::Fader {
                fader: Fader::Drums,
                position: 0.3,
            },
            Command::Fader {
                fader: Fader::Metronome,
                position: 0.4,
            },
            Command::Fader {
                fader: Fader::Instrument(InstrumentName::Kick),
                position: 0.5,
            },
        ],
    );
    assert_eq!(s.mixer.drums, 0.3);
    assert_eq!(s.mixer.metronome, 0.4);
    assert_eq!(s.mixer.kick.level, 0.5);
    assert_eq!(s.mixer.snare.level, 1.0);
}

#[test]
fn pattern_commands_change_the_pattern() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::Bars { count: 2 },
            Command::Pulse {
                value: PulseName::DottedEighth,
            },
            Command::Feel {
                feel: FeelName::HalfTime,
            },
        ],
    );
    assert_eq!(s.bars, 2);
    assert_eq!(s.hi_hat.pulse, PulseName::DottedEighth);
    let snare: Vec<u32> = session
        .groove()
        .hits
        .iter()
        .filter(|h| h.instrument == InstrumentName::Snare)
        .map(|h| h.tick)
        .collect();
    assert_eq!(snare, [24, 72]);
}

#[test]
fn ghost_notes_show_their_level_and_random() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::Ghosts { count: 2 },
            Command::GenerateGhosts,
            Command::GhostRandomCount { count: 5 },
            Command::Random {
                part: RandomPart::Ghosts,
                step: RandomStep::Fresh,
            },
        ],
    );
    assert_eq!(s.snare.ghosts, 2);
    assert_eq!(s.snare.ghost_level, 2);
    assert_eq!(s.snare.ghost_random_count, 5);
    let random = s.snare.ghost_random;
    assert_eq!((random.on, random.heard, random.index), (true, 1, 0));
    let ghosts = session
        .groove()
        .hits
        .into_iter()
        .filter(|h| h.kind == KindName::Ghost);
    assert_eq!(ghosts.count(), 5, "Random's count, not Generate's");
}

#[test]
fn kicks_report_their_counts() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::BaseKicks { count: 3 },
            Command::GenerateBaseKicks,
            Command::ExtraKicks { count: 1 },
            Command::GenerateExtraKicks,
        ],
    );
    assert_eq!(s.kick.base, 3);
    assert_eq!(s.kick.extra, 1);
    assert_eq!(s.kick.extra_level, 2);
}

#[test]
fn kick_random_plays_its_count_on_top_of_each_ones() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::Bars { count: 2 },
            Command::KickRandomCount { count: 3 },
            Command::Random {
                part: RandomPart::Kicks,
                step: RandomStep::Fresh,
            },
        ],
    );
    assert_eq!(s.kick.random_count, 3);
    assert!(s.kick.random.on);
    let kicks = session
        .groove()
        .hits
        .into_iter()
        .filter(|h| h.instrument == InstrumentName::Kick);
    assert_eq!(kicks.count(), 2 + 3);
    let s = apply(&mut session, &[Command::GenerateBaseKicks]);
    assert!(!s.kick.random.on, "Generate takes over");
}

#[test]
fn the_view_is_kept() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[Command::View {
            view: View::Scrolled,
        }],
    );
    assert_eq!(s.view, View::Scrolled);
}

#[test]
fn the_snapshot_reads_as_the_ui_expects() {
    let (session, _engine) = session();
    let json = serde_json::to_value(session.snapshot()).unwrap();
    assert_eq!(json["hiHat"]["pulse"], "8");
    assert_eq!(json["snare"]["feel"], "basic");
    assert_eq!(json["ticksPerBar"], 48);
    assert_eq!(json["crash"], "once");
    assert_eq!(json["snare"]["ghostRandom"]["on"], false);
    let first = &json["notation"]["bars"][0][0];
    assert_eq!(first["events"][0]["label"], "8");
    assert_eq!(first["tuplet"], serde_json::Value::Null);
    assert_eq!(json["limits"]["ghostLevels"], 4);
}

#[test]
fn reconnecting_keeps_every_setting_but_stops() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::StartStop,
            Command::Bpm { bpm: 93.0 },
            Command::Metronome,
            Command::Drums,
            Command::Subdivision {
                value: SubdivisionName::Sixteenth,
            },
            Command::BarSkip { play: 3, skip: 1 },
            Command::Crash {
                rule: CrashName::Every(8),
            },
            Command::Fader {
                fader: Fader::Drums,
                position: 0.2,
            },
            Command::Fader {
                fader: Fader::Instrument(InstrumentName::HiHat),
                position: 0.6,
            },
            Command::Solo {
                instrument: InstrumentName::Kick,
            },
            Command::Mute {
                instrument: InstrumentName::Snare,
            },
            Command::Ghosts { count: 2 },
            Command::MetronomeSound,
            Command::SoundPreset {
                preset: PresetName::Metal,
            },
        ],
    );
    let (_new_engine, remote) = Engine::new(44_100);
    session.reconnect(remote);
    assert_eq!(session.kit().rate(), 44_100, "the kit made at the new rate");
    let after = session.snapshot();
    assert!(!after.playing);
    assert_eq!(
        after,
        Snapshot {
            playing: false,
            ..s
        }
    );
}

#[test]
fn a_stopped_session_has_no_playhead() {
    let (mut session, _engine) = session();
    assert_eq!(session.playhead(0.0), None);
}

#[test]
fn hi_hat_accents_go_on_the_beats_and_are_spelled() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[Command::HiHatAccents {
            accents: HiHatAccentsName::Beats,
        }],
    );
    assert_eq!(s.hi_hat.accents, HiHatAccentsName::Beats);
    let accented: Vec<u32> = session
        .groove()
        .hits
        .iter()
        .filter(|h| h.instrument == InstrumentName::HiHat && h.kind == KindName::Accent)
        .map(|h| h.tick)
        .collect();
    assert_eq!(accented, [0, 12, 24, 36]);
}

#[test]
fn the_sound_button_steps_through_the_six_and_round() {
    let (mut session, _engine) = session();
    assert_eq!(session.snapshot().metronome_sound, ClickSoundName::Click);
    let s = apply(&mut session, &[const { Command::MetronomeSound }; 5]);
    assert_eq!(s.metronome_sound, ClickSoundName::Electronic);
    let s = apply(&mut session, &[Command::MetronomeSound]);
    assert_eq!(s.metronome_sound, ClickSoundName::Click);
}

#[test]
fn a_new_session_plays_the_rock_kit() {
    let (session, _engine) = session();
    assert_eq!(session.snapshot().kit, KitView::Preset(PresetName::Rock));
    assert_eq!(session.kit().rate(), 48_000);
    for instrument in Instrument::ALL {
        assert!(session.kit().sound(instrument).is_some(), "{instrument:?}");
    }
}

#[test]
fn one_choice_changes_the_whole_kit() {
    let (mut session, _engine) = session();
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
    let (mut session, engine) = session();
    session.set_library(Library::new(dir.path()));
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
    let (mut session, _engine) = session();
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
    let (mut session, _engine) = session();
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
    let (mut session, _engine) = session();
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
    let saved = Library::new(dir.path()).load(id).unwrap();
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
fn without_a_library_a_kit_plays_but_isnt_saved() {
    let (mut session, _engine) = session();
    apply(&mut session, &[Command::NewKit]);
    let s = apply(&mut session, &[Command::SaveKit { name: "A".into() }]);
    assert!(matches!(s.kit_error, Some(KitError::Storage { .. })));
    assert!(s.editor.is_some());
}

#[test]
fn a_theme_is_chosen_and_kept() {
    let (mut session, _engine) = session();
    let s = apply(&mut session, &[Command::Theme { theme: Theme::Sky }]);
    assert_eq!(s.theme, Theme::Sky);
}

/// A session keeping its grooves in `dir`.
fn session_with_grooves(dir: &TempDir) -> (Session, Engine) {
    let (mut session, engine) = session();
    session.set_grooves(Grooves::new(dir.path()));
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
    let (mut session, _engine) = session();
    let s = apply(&mut session, &[Command::SaveGroove { name: "A".into() }]);
    assert!(matches!(
        s.grooves_error,
        Some(GroovesError::Storage { .. })
    ));
}

#[test]
fn the_background_stops_playing_only_with_screen_off_play_turned_off() {
    let (mut session, _engine) = session();
    assert!(session.snapshot().screen_off, "on at first");
    apply(&mut session, &[Command::StartStop]);
    session.backgrounded();
    assert!(session.snapshot().playing);
    apply(&mut session, &[Command::ScreenOff { on: false }]);
    session.backgrounded();
    let s = session.snapshot();
    assert!(!s.playing);
    assert!(!s.screen_off);
}

#[test]
fn a_language_is_chosen_and_kept() {
    let (mut session, _engine) = session();
    assert_eq!(session.snapshot().language, Language::Phone);
    let s = apply(
        &mut session,
        &[Command::Language {
            language: Language::Russian,
        }],
    );
    assert_eq!(s.language, Language::Russian);
}

#[test]
fn the_screen_starts_held_upright_and_the_padlock_frees_it() {
    let (mut session, _engine) = session();
    assert_eq!(session.snapshot().rotation_lock, Some(Rotation::Portrait));
    let s = apply(&mut session, &[Command::RotationLock { rotation: None }]);
    assert_eq!(s.rotation_lock, None);
    let s = apply(
        &mut session,
        &[Command::RotationLock {
            rotation: Some(Rotation::ReversePortrait),
        }],
    );
    assert_eq!(s.rotation_lock, Some(Rotation::ReversePortrait));
}

#[test]
fn drums_off_leave_the_metronome_and_keep_the_fader() {
    let (mut session, _engine) = session();
    let s = apply(
        &mut session,
        &[
            Command::Fader {
                fader: Fader::Drums,
                position: 0.3,
            },
            Command::Drums,
        ],
    );
    assert!(!s.mixer.drums_on);
    assert_eq!(s.mixer.drums, 0.3, "the fader stays where it was");
    assert!(s.metronome);
    let s = apply(&mut session, &[Command::Drums]);
    assert!(s.mixer.drums_on);
}
