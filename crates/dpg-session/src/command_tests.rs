use super::*;

fn parse(json: &str) -> Command {
    serde_json::from_str(json).unwrap()
}

#[test]
fn commands_read_from_the_ui_json() {
    assert_eq!(parse(r#"{"type":"startStop"}"#), Command::StartStop);
    assert_eq!(parse(r#"{"type":"drums"}"#), Command::Drums);
    assert_eq!(
        parse(r#"{"type":"nudgeBpm","by":-1}"#),
        Command::NudgeBpm { by: -1.0 }
    );
    assert_eq!(
        parse(r#"{"type":"hiHatAccents","accents":"offbeats"}"#),
        Command::HiHatAccents {
            accents: HiHatAccentsName::Offbeats
        }
    );
    assert_eq!(
        parse(r#"{"type":"pulse","value":"8."}"#),
        Command::Pulse {
            value: PulseName::DottedEighth
        }
    );
    assert_eq!(
        parse(r#"{"type":"metronomeSound","sound":"clave"}"#),
        Command::MetronomeSound {
            sound: ClickSoundName::Clave
        }
    );
    assert_eq!(
        parse(r#"{"type":"barSkip","play":2,"skip":1}"#),
        Command::BarSkip { play: 2, skip: 1 }
    );
    assert_eq!(
        parse(r#"{"type":"crash","rule":"never"}"#),
        Command::Crash {
            rule: CrashName::Never
        }
    );
    assert_eq!(
        parse(r#"{"type":"crash","rule":{"every":4}}"#),
        Command::Crash {
            rule: CrashName::Every(4)
        }
    );
    assert_eq!(
        parse(r#"{"type":"swing","notes":"sixteenths","place":0.75}"#),
        Command::Swing {
            notes: SwingNotes::Sixteenths,
            place: 0.75
        }
    );
    assert_eq!(
        parse(r#"{"type":"theme","theme":"rose"}"#),
        Command::Theme { theme: Theme::Rose }
    );
    assert_eq!(
        parse(r#"{"type":"corners","corners":"square"}"#),
        Command::Corners {
            corners: Corners::Square
        }
    );
    assert_eq!(
        parse(r#"{"type":"corners","corners":"circle"}"#),
        Command::Corners {
            corners: Corners::Circle
        }
    );
    assert_eq!(
        parse(r#"{"type":"random","part":"ghosts","step":"back"}"#),
        Command::Random {
            part: RandomPart::Ghosts,
            step: RandomStep::Back
        }
    );
    assert_eq!(
        parse(r#"{"type":"kickRandomCount","count":5}"#),
        Command::KickRandomCount { count: 5 }
    );
    assert_eq!(
        parse(r#"{"type":"note","instrument":"snare","tick":9,"kind":"ghost"}"#),
        Command::Note {
            instrument: InstrumentName::Snare,
            tick: 9,
            kind: Some(KindName::Ghost)
        }
    );
    assert_eq!(
        parse(r#"{"type":"note","instrument":"kick","tick":0}"#),
        Command::Note {
            instrument: InstrumentName::Kick,
            tick: 0,
            kind: None
        }
    );
    assert_eq!(
        parse(r#"{"type":"view","view":"scrolled"}"#),
        Command::View {
            view: View::Scrolled
        }
    );
}

#[test]
fn faders_name_their_channel() {
    let fader = |name: &str| match parse(&format!(
        r#"{{"type":"fader","fader":"{name}","position":0.5}}"#
    )) {
        Command::Fader { fader, .. } => fader,
        other => panic!("{other:?}"),
    };
    assert_eq!(fader("metronome"), Fader::Metronome);
    assert_eq!(fader("hiHat"), Fader::Instrument(InstrumentName::HiHat));
}

#[test]
fn there_is_no_drums_fader() {
    let json = r#"{"type":"fader","fader":"drums","position":0.5}"#;
    assert!(serde_json::from_str::<Command>(json).is_err());
}

#[test]
fn an_unknown_command_is_an_error() {
    assert!(serde_json::from_str::<Command>(r#"{"type":"dance"}"#).is_err());
    assert!(serde_json::from_str::<Command>(r#"{"type":"pulse","value":"32"}"#).is_err());
}

#[test]
fn kit_commands_read_from_the_ui_json() {
    assert_eq!(
        parse(r#"{"type":"renameKit","id":3,"name":"Studio"}"#),
        Command::RenameKit {
            id: 3,
            name: "Studio".into()
        }
    );
    assert_eq!(
        parse(r#"{"type":"clearSample","instrument":"hiHat","layer":"ghost"}"#),
        Command::ClearSample {
            instrument: InstrumentName::HiHat,
            layer: Layer::Ghost
        }
    );
    assert_eq!(
        parse(r#"{"type":"soundKit","id":3}"#),
        Command::SoundKit { id: 3 }
    );
    assert_eq!(
        parse(r#"{"type":"restorePresets"}"#),
        Command::RestorePresets
    );
}

#[test]
fn grooves_and_settings_read_from_the_ui_json() {
    assert_eq!(
        parse(r#"{"type":"saveGroove","name":"Funk"}"#),
        Command::SaveGroove {
            name: "Funk".into()
        }
    );
    assert_eq!(
        parse(r#"{"type":"openGroove","id":3}"#),
        Command::OpenGroove { id: 3 }
    );
    assert_eq!(
        parse(r#"{"type":"screenOff","on":false}"#),
        Command::ScreenOff { on: false }
    );
    assert_eq!(
        parse(r#"{"type":"language","language":"russian"}"#),
        Command::Language {
            language: Language::Russian
        }
    );
    assert_eq!(
        parse(r#"{"type":"rotationLock","rotation":"reverseLandscape"}"#),
        Command::RotationLock {
            rotation: Some(Rotation::ReverseLandscape)
        }
    );
    assert_eq!(
        parse(r#"{"type":"rotationLock","rotation":null}"#),
        Command::RotationLock { rotation: None }
    );
}
