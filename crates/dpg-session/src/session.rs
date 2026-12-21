//! The app's session: the parts, the engine's remote and the screen's own
//! choices together. A command changes them; a snapshot reports them.
//! The kit side is in `session_kit`, saved grooves in `session_grooves`;
//! the snapshot, the state and the playhead sit beside their types.

use std::io;

use dpg_engine::{BarSkip, Channel, Remote, Swing};
use dpg_samples::{Kit, Preset};
use drum_patterns::{Instrument, Pattern};
use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::command::{Command, Fader, SwingNotes};
use crate::groove_folder::{GrooveEntry, GrooveFolder};
use crate::kit_folder::{KitEntry, KitFolder};
use crate::parts::Parts;
use crate::playhead::Glide;
use crate::preset_edits::PresetEdits;
use crate::session_grooves::Opened;
use crate::session_kit::{Choice, preset_kit};
use crate::settings::{Corners, Language, Rotation, Theme, View};
use crate::snapshot::{GroovesError, KitError};

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;

/// The screen's state, driving the engine.
pub struct Session {
    pub(crate) remote: Remote,
    pub(crate) parts: Parts,
    pub(crate) pattern: Pattern,
    pub(crate) view: View,
    pub(crate) theme: Theme,
    pub(crate) corners: Corners,
    pub(crate) rng: StdRng,
    pub(crate) glide: Glide,
    pub(crate) choice: Choice,
    pub(crate) kit_folder: Option<KitFolder>,
    /// The saved kits, read again after each change to them.
    pub(crate) kits: Vec<KitEntry>,
    pub(crate) preset_edits: Option<PresetEdits>,
    /// The presets with edits, read again after each change to them.
    pub(crate) edited: Vec<Preset>,
    pub(crate) kit_error: Option<KitError>,
    /// The kit the engine plays.
    pub(crate) kit: Kit,
    pub(crate) groove_folder: Option<GrooveFolder>,
    /// The saved grooves, read again after each change to them.
    pub(crate) groove_list: Vec<GrooveEntry>,
    pub(crate) grooves_error: Option<GroovesError>,
    /// The saved groove last opened or saved, as it was then.
    pub(crate) open: Option<Opened>,
    /// Play with the screen off: playing goes on in the background.
    pub(crate) screen_off: bool,
    pub(crate) language: Language,
    /// Where the screen is held; `None` turns it with the phone.
    pub(crate) rotation_lock: Option<Rotation>,
}

impl Session {
    /// A first groove from `seed`, sent to the engine behind `remote`.
    /// The seed decides every random choice from here on.
    pub fn new(mut remote: Remote, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let parts = Parts::new(&mut rng);
        let pattern = parts.build();
        remote.set_pattern(pattern.clone());
        let kit = preset_kit(Preset::default(), remote.rate());
        send_kit(&mut remote, &kit);
        remote.set_metronome(true);
        Self {
            remote,
            parts,
            pattern,
            view: View::default(),
            theme: Theme::default(),
            corners: Corners::default(),
            rng,
            glide: Glide::default(),
            choice: Choice::factory(Preset::default()),
            kit_folder: None,
            kits: Vec::new(),
            preset_edits: None,
            edited: Vec::new(),
            kit_error: None,
            kit,
            groove_folder: None,
            groove_list: Vec::new(),
            grooves_error: None,
            open: None,
            screen_off: true,
            language: Language::default(),
            rotation_lock: Some(Rotation::Portrait),
        }
    }

    /// The app went to the background - the screen locked, another app
    /// opened. Playing stops there unless Play with the screen off is on.
    pub fn backgrounded(&mut self) {
        if !self.screen_off {
            self.remote.stop();
        }
    }

    /// The kit the engine plays, as the Sound menu chose it.
    #[cfg(test)]
    pub(crate) fn kit(&self) -> &Kit {
        &self.kit
    }

    /// Frees what the audio thread let go of and sends what waited for
    /// room - called on the shell's timer between commands.
    pub fn poll(&mut self) {
        self.remote.poll();
    }

    /// Moves the session to a new engine - after the output was lost to a
    /// phone call or a device change - and returns the old remote. Every
    /// setting and the pattern carry over; playing doesn't, so sound
    /// never comes back on its own.
    pub fn reconnect(&mut self, mut remote: Remote) -> Remote {
        let old = &self.remote;
        remote.set_bpm(old.bpm());
        remote.set_metronome(old.metronome());
        remote.set_subdivision(old.subdivision());
        remote.set_click_sound(old.click_sound());
        remote.set_bar_skip(old.bar_skip());
        remote.set_crash(old.crash());
        remote.set_swing(old.swing());
        remote.mix().set_all(&old.mix().snapshot());
        remote.set_pattern(self.pattern.clone());
        // The new output may run at another rate: the kit is made afresh.
        self.kit = self.make_kit(remote.rate());
        send_kit(&mut remote, &self.kit);
        std::mem::replace(&mut self.remote, remote)
    }

    /// Carries out `command`. `now` is a steady clock in seconds, for Tap
    /// tempo.
    pub fn apply(&mut self, command: Command, now: f64) {
        self.remote.poll();
        self.kit_error = None;
        self.grooves_error = None;
        let remote = &self.remote;
        let mix = remote.mix();
        match command {
            Command::StartStop if remote.is_playing() => remote.stop(),
            Command::StartStop => remote.play(),
            Command::Bpm { bpm } => remote.set_bpm(bpm),
            Command::NudgeBpm { by } => remote.set_bpm(remote.bpm() + by),
            Command::Tap => {
                self.remote.tap(now);
            }
            Command::Metronome => remote.set_metronome(!remote.metronome()),
            Command::Drums => {
                let mix = remote.mix();
                mix.set_drums_on(!mix.snapshot().drums_on);
            }
            Command::MetronomeSound { sound } => remote.set_click_sound(sound.into()),
            Command::SoundPreset { preset } => self.choose_preset(preset.into()),
            Command::SoundKit { id } => self.choose_saved(id),
            Command::KitFill { preset } => self.set_fill(preset.into()),
            Command::ClearSample { instrument, layer } => {
                self.change_sample(instrument.into(), layer, None);
            }
            Command::CopyKit { name } => self.copy_kit(&name),
            Command::RenameKit { id, name } => self.rename_kit(id, &name),
            Command::DeleteKit { id } => self.delete_kit(id),
            Command::RestorePresets => self.restore_presets(),
            Command::Subdivision { value } => remote.set_subdivision(value.into()),
            Command::View { view } => self.view = view,
            Command::Theme { theme } => self.theme = theme,
            Command::Corners { corners } => self.corners = corners,
            Command::ScreenOff { on } => self.screen_off = on,
            Command::Language { language } => self.language = language,
            Command::RotationLock { rotation } => self.rotation_lock = rotation,
            Command::SaveGroove { name } => self.save_groove(&name),
            Command::SaveGrooveOver { id } => self.save_groove_over(id),
            Command::OpenGroove { id } => self.open_saved(id),
            Command::DeleteGroove { id } => self.delete_groove(id),
            Command::BarSkip { play, skip } => remote.set_bar_skip(BarSkip::new(play, skip)),
            Command::BarSkipOff => remote.set_bar_skip(None),
            Command::Crash { rule } => remote.set_crash(rule.into()),
            Command::Swing { notes, place } => {
                let swing = remote.swing();
                remote.set_swing(match notes {
                    SwingNotes::Eighths => Swing::new(place, swing.sixteenths()),
                    SwingNotes::Sixteenths => Swing::new(swing.eighths(), place),
                });
            }
            Command::Fader { fader, position } => match fader {
                Fader::Metronome => mix.set_level(Channel::Metronome, position),
                Fader::Instrument(i) => mix.set_level(channel(i.into()), position),
            },
            Command::Solo { instrument } => {
                let channel = channel(instrument.into());
                mix.set_solo(channel, !mix.snapshot().soloed(channel));
            }
            Command::Mute { instrument } => {
                let channel = channel(instrument.into());
                mix.set_mute(channel, !mix.snapshot().muted(channel));
            }
            Command::Bars { count } => self.change(|p, _| p.set_bars(count)),
            Command::Pulse { value } => self.change(|p, _| p.set_pulse(value.into())),
            Command::Random { part, step } => self.change(|p, rng| p.random(part, step, rng)),
            Command::Density { percent } => self.change(|p, _| p.set_density(percent)),
            Command::HiHatAccents { accents } => {
                self.change(|p, _| p.set_hi_hat_accents(accents.into()));
            }
            Command::Feel { feel } => self.change(|p, _| p.set_feel(feel.into())),
            Command::Accents { count } => self.change(|p, _| p.set_accents(count)),
            Command::GenerateAccents => self.change(Parts::generate_accents),
            Command::Ghosts { count } => self.change(|p, _| p.set_ghosts(count)),
            Command::GenerateGhosts => self.change(Parts::generate_ghosts),
            Command::GhostRandomCount { count } => {
                self.change(|p, _| p.set_ghost_random_count(count));
            }
            Command::KickRandomCount { count } => {
                self.change(|p, _| p.set_kick_random_count(count));
            }
            Command::BaseKicks { count } => self.change(|p, _| p.set_base_kicks(count)),
            Command::GenerateBaseKicks => self.change(Parts::generate_base_kicks),
            Command::ExtraKicks { count } => self.change(|p, _| p.set_extra_kicks(count)),
            Command::GenerateExtraKicks => self.change(Parts::generate_extra_kicks),
            Command::Note {
                instrument,
                tick,
                kind,
            } => self.change(|p, _| p.set_note(tick, instrument.into(), kind.map(Into::into))),
            Command::ClearSixteenths => self.change(|p, _| p.clear_sixteenths()),
        }
    }

    /// Changes the parts - drawing from the session's RNG if it needs to -
    /// and plays the pattern they build.
    fn change(&mut self, f: impl FnOnce(&mut Parts, &mut StdRng)) {
        f(&mut self.parts, &mut self.rng);
        self.rebuild();
    }

    /// Builds the pattern again and sends it; the engine plays it from
    /// the same place in the bar.
    fn rebuild(&mut self) {
        self.pattern = self.parts.build();
        self.remote.set_pattern(self.pattern.clone());
    }
}

/// Sends a copy of `kit`; the session keeps its own to change and send
/// again.
pub(crate) fn send_kit(remote: &mut Remote, kit: &Kit) {
    remote
        .set_kit(kit.clone())
        .expect("every kit is made at the output's rate");
}

pub(crate) fn no_folder(what: &str) -> io::Error {
    io::Error::other(format!("no folder for {what}"))
}

fn channel(instrument: Instrument) -> Channel {
    instrument.into()
}
