use dpg_engine::{DEFAULT_BPM, Engine};
use drum_patterns::Grid;

use crate::taps::Taps;

use super::*;
use crate::command::SwingNotes;
use crate::names::{
    ClickSoundName, CrashName, FeelName, HiHatAccentsName, InstrumentName, KindName, PresetName,
    PulseName, SubdivisionName,
};
use crate::parts::{RandomPart, RandomStep};
use crate::snapshot::{BarSkipView, MixerView, Snapshot};
use crate::test_util::{apply, session};

#[test]
fn a_new_session_starts_as_the_spec_says() {
    let (session, _engine) = session(1);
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
    assert_eq!(s.corners, Corners::Rounded);
    assert_eq!(s.hi_hat.pulse, PulseName::Eighth);
    assert_eq!(s.hi_hat.accents, HiHatAccentsName::Beats);
    assert_eq!(s.snare.feel, FeelName::Basic);
}

#[test]
fn the_same_seed_starts_the_same_groove() {
    let (a, _ea) = session(1);
    let (b, _eb) = session(1);
    assert_eq!(a.groove().hits, b.groove().hits);
}

#[test]
fn transport_and_tempo() {
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
    let s = apply(
        &mut session,
        &[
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
    assert_eq!(s.mixer.metronome, 0.4);
    assert_eq!(s.mixer.kick.level, 0.5);
    assert_eq!(s.mixer.snare.level, 1.0);
}

#[test]
fn the_crash_has_a_level_of_its_own() {
    let (mut session, _engine) = session(1);
    let before = session.snapshot().mixer;
    let s = apply(
        &mut session,
        &[Command::Fader {
            fader: Fader::Instrument(InstrumentName::Crash),
            position: 0.3,
        }],
    );
    assert_eq!(s.mixer.crash, 0.3);
    let others = |m: &MixerView| (m.drums_on, m.metronome, m.hi_hat, m.snare, m.kick);
    assert_eq!(others(&s.mixer), others(&before), "no other level moves");
}

#[test]
fn pattern_commands_change_the_pattern() {
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
    let s = apply(
        &mut session,
        &[
            Command::BaseKicks { count: 3 },
            Command::GenerateBaseKicks,
            Command::ExtraKicks { count: 1 },
            Command::GenerateExtraKicks,
        ],
    );
    assert_eq!((s.kick.base.low, s.kick.base.high), (3, 3));
    assert_eq!((s.kick.extra.low, s.kick.extra.high), (1, 1));
    assert_eq!(s.kick.extra_level, 2);
}

#[test]
fn kick_random_plays_its_count_on_top_of_each_ones() {
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
    let s = apply(
        &mut session,
        &[Command::View {
            view: View::Scrolled,
        }],
    );
    assert_eq!(s.view, View::Scrolled);
}

#[test]
fn each_swing_slider_moves_its_own_notes_within_the_range() {
    let (mut session, _engine) = session(1);
    let places = |s: &Snapshot| (s.swing.eighths, s.swing.sixteenths);
    assert_eq!(places(&session.snapshot()), (0.5, 0.5));
    let s = apply(
        &mut session,
        &[Command::Swing {
            notes: SwingNotes::Eighths,
            place: 0.6,
        }],
    );
    assert_eq!(places(&s), (0.6, 0.5));
    let s = apply(
        &mut session,
        &[
            Command::Swing {
                notes: SwingNotes::Sixteenths,
                place: 0.9,
            },
            Command::Swing {
                notes: SwingNotes::Eighths,
                place: 0.1,
            },
        ],
    );
    assert_eq!(places(&s), (0.5, 0.75), "held to straight..dotted");
}

#[test]
fn a_swing_slider_with_no_note_to_move_says_so() {
    let (mut session, _engine) = session(1);
    let s = session.snapshot();
    assert!(s.metronome, "on at first");
    assert_eq!(
        (s.swing.eighths_move, s.swing.sixteenths_move),
        (true, false),
        "a groove of 8ths, nothing between them"
    );
    let pulse = |value| Command::Pulse { value };
    let s = apply(&mut session, &[pulse(PulseName::Sixteenth)]);
    assert!(s.swing.sixteenths_move, "the hi-hat's 16ths");
    let s = apply(
        &mut session,
        &[
            pulse(PulseName::Eighth),
            Command::Subdivision {
                value: SubdivisionName::Sixteenth,
            },
        ],
    );
    assert!(s.swing.sixteenths_move, "the metronome's 16ths");
    let s = apply(&mut session, &[Command::Metronome]);
    assert!(!s.swing.sixteenths_move, "nothing once it's off");
}

#[test]
fn reconnecting_keeps_every_setting_but_stops() {
    let (mut session, _engine) = session(1);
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
            Command::Swing {
                notes: SwingNotes::Sixteenths,
                place: 0.7,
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
            Command::MetronomeSound {
                sound: ClickSoundName::Cowbell,
            },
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
fn hi_hat_accents_go_on_the_beats_and_are_spelled() {
    let (mut session, _engine) = session(1);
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
fn the_metronome_plays_the_sound_chosen() {
    let (mut session, _engine) = session(1);
    assert_eq!(session.snapshot().metronome_sound, ClickSoundName::Click);
    let s = apply(
        &mut session,
        &[Command::MetronomeSound {
            sound: ClickSoundName::Bongo,
        }],
    );
    assert_eq!(s.metronome_sound, ClickSoundName::Bongo);
}

#[test]
fn a_theme_is_chosen_and_kept() {
    let (mut session, _engine) = session(1);
    let s = apply(&mut session, &[Command::Theme { theme: Theme::Sky }]);
    assert_eq!(s.theme, Theme::Sky);
}

#[test]
fn square_corners_are_chosen_and_kept() {
    let (mut session, _engine) = session(1);
    let s = apply(
        &mut session,
        &[Command::Corners {
            corners: Corners::Square,
        }],
    );
    assert_eq!(s.corners, Corners::Square);
}

#[test]
fn the_background_stops_playing_only_with_screen_off_play_turned_off() {
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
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
    let (mut session, _engine) = session(1);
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
fn drums_off_leave_the_metronome() {
    let (mut session, _engine) = session(1);
    let s = apply(&mut session, &[Command::Drums]);
    assert!(!s.mixer.drums_on);
    assert!(s.metronome);
    let s = apply(&mut session, &[Command::Drums]);
    assert!(s.mixer.drums_on);
}

#[test]
fn a_note_set_by_hand_shows_in_the_menus_counts_and_marks() {
    let (mut session, _engine) = session(1);
    session.apply(Command::Bars { count: 2 }, 0.0);
    let note = |instrument, tick, kind| Command::Note {
        instrument,
        tick,
        kind,
    };
    let free = (48..96)
        .step_by(6)
        .find(|&t| {
            let p = &session.pattern;
            p.get(t, Instrument::Snare).is_none() && p.get(t, Instrument::Kick).is_none()
        })
        .unwrap();
    session.apply(
        note(InstrumentName::Kick, free, Some(KindName::Normal)),
        0.0,
    );
    session.apply(note(InstrumentName::HiHat, 0, None), 0.0);
    let s = session.snapshot();
    assert_eq!((s.kick.base.low, s.kick.base.high), (2, 3));
    assert!(s.hi_hat.edited);
    assert!(!s.snare.edited && !s.kick.edited);
}

#[test]
fn a_triplet_pulse_puts_the_groove_on_triplets_and_nothing_swings() {
    let (mut session, _engine) = session(1);
    let s = apply(
        &mut session,
        &[
            Command::Swing {
                notes: SwingNotes::Eighths,
                place: 0.75,
            },
            Command::Pulse {
                value: PulseName::EighthTriplet,
            },
        ],
    );
    assert_eq!(session.pattern.grid(), Grid::Triplet);
    let off: Vec<u32> = session
        .pattern
        .hits()
        .iter()
        .map(|h| h.tick)
        .filter(|t| t % 4 != 0)
        .collect();
    assert!(
        off.is_empty(),
        "hi-hat, snare and kicks on 8th triplets: {off:?}"
    );
    assert_eq!(
        (s.swing.eighths_move, s.swing.sixteenths_move),
        (false, false)
    );
    assert_eq!(s.swing.eighths, 0.75, "kept for the straight grid");
    let s = apply(
        &mut session,
        &[Command::Pulse {
            value: PulseName::Eighth,
        }],
    );
    assert_eq!(session.pattern.grid(), Grid::Straight);
    assert!(s.swing.eighths_move);
}

#[test]
fn a_pulse_onto_the_other_grid_takes_the_notes_set_by_hand() {
    let (mut session, _engine) = session(1);
    let pulse = |value| Command::Pulse { value };
    apply(
        &mut session,
        &[
            Command::Note {
                instrument: InstrumentName::Kick,
                tick: 21,
                kind: Some(KindName::Normal),
            },
            pulse(PulseName::Sixteenth),
        ],
    );
    assert_ne!(
        session.parts.taps,
        Taps::default(),
        "the same grid keeps them"
    );
    apply(&mut session, &[pulse(PulseName::SixteenthTriplet)]);
    assert_eq!(session.parts.taps, Taps::default());
    assert_eq!(session.parts.extra_kicks.count(), 1, "the count they left");
}
