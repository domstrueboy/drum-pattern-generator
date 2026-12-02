//! The app's session: the parts, the engine's remote and the screen's own
//! choices together. A command changes them; a snapshot reports them.

use std::io;

use dpg_engine::{BarSkip, Channel, Remote, gains};
use dpg_samples::{Kit, Preset, preset_sound};
use drum_patterns::{Instrument, Pattern};
use rand::SeedableRng;
use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};

use crate::command::{Command, Fader};
use crate::groove::{GrooveError, GrooveFile, pack};
use crate::grooves::{GrooveEntry, Grooves};
use crate::kits::{KitEntry, Layer, Library, Sample, UserKit};
use crate::names::InstrumentName;
use crate::notation::notation;
use crate::parts::Parts;
use crate::playhead::{Glide, Playhead, blink, lights, locate};
use crate::snapshot::{
    BarSkipView, ChannelView, EditorView, GroovesError, HiHatView, HitView, KickView, KitError,
    KitView, LIMITS, MixerView, Snapshot, SnareView,
};
use crate::state::{MetronomeFile, MixerFile, STATE_VERSION, StateFile};

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;

/// How the notation lays out several bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum View {
    /// All bars visible, one under another.
    #[default]
    Stacked,
    /// One row, scrolled left and right.
    Scrolled,
}

/// The screen's colours, as Settings lists them: four dark, four
/// light. A light one turns the screen to dark ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    /// Near black: the screen's first look.
    #[default]
    Black,
    /// Deep blue.
    Navy,
    /// Deep purple.
    Plum,
    /// Deep green.
    Green,
    /// Warm white.
    White,
    /// Pale yellow.
    Cream,
    /// Pale pink.
    Rose,
    /// Pale blue.
    Sky,
}

/// The screen's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    /// The phone's own: Russian on a Russian phone, else English.
    #[default]
    Phone,
    /// English.
    English,
    /// Russian.
    Russian,
}

/// Which way up the screen is, a quarter turn at a time from the
/// phone's own portrait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Rotation {
    /// Upright: the screen's first look.
    Portrait,
    /// On its side, a quarter turn left.
    Landscape,
    /// Upside down.
    ReversePortrait,
    /// On its other side.
    ReverseLandscape,
}

/// The kit chosen in the Sound menu.
#[derive(Debug, Clone, PartialEq)]
enum Choice {
    Preset(Preset),
    /// A saved kit, its files held so it can be made again at a new rate.
    Saved {
        id: u32,
        kit: Box<UserKit>,
    },
}

/// The kit editor: the kit being made, and the saved kit it changes.
struct Editor {
    editing: Option<u32>,
    kit: UserKit,
}

/// The screen's state, driving the engine.
pub struct Session {
    remote: Remote,
    parts: Parts,
    laps: Vec<Pattern>,
    view: View,
    theme: Theme,
    rng: StdRng,
    glide: Glide,
    choice: Choice,
    /// While open, its kit plays instead of the choice.
    editor: Option<Editor>,
    library: Option<Library>,
    /// The library's kits, read again after each change to it.
    kits: Vec<KitEntry>,
    kit_error: Option<KitError>,
    /// The kit the engine plays.
    kit: Kit,
    grooves: Option<Grooves>,
    /// The saved grooves, read again after each change to them.
    groove_list: Vec<GrooveEntry>,
    grooves_error: Option<GroovesError>,
    /// Play with the screen off: playing goes on in the background.
    screen_off: bool,
    language: Language,
    /// Where the screen is held; `None` turns it with the phone.
    rotation_lock: Option<Rotation>,
}

/// The whole kit in one style, made at `rate` off the audio thread and
/// handed over whole.
fn preset_kit(preset: Preset, rate: u32) -> Kit {
    let mut kit = Kit::new(rate);
    for instrument in Instrument::ALL {
        kit.set(instrument, preset_sound(preset, instrument, rate));
    }
    kit
}

impl Session {
    /// A first groove from `seed`, sent to the engine behind `remote`.
    /// The seed decides every random choice from here on.
    pub fn new(mut remote: Remote, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let parts = Parts::new(&mut rng);
        let laps = parts.build_laps();
        remote.set_laps(laps.clone());
        let kit = preset_kit(Preset::default(), remote.rate());
        send_kit(&mut remote, &kit);
        remote.set_metronome(true);
        Self {
            remote,
            parts,
            laps,
            view: View::default(),
            theme: Theme::default(),
            rng,
            glide: Glide::default(),
            choice: Choice::Preset(Preset::default()),
            editor: None,
            library: None,
            kits: Vec::new(),
            kit_error: None,
            kit,
            grooves: None,
            groove_list: Vec::new(),
            grooves_error: None,
            screen_off: true,
            language: Language::default(),
            rotation_lock: Some(Rotation::Portrait),
        }
    }

    /// Keeps the user's kits in `library`; without one they can be made
    /// and played but not saved.
    pub fn set_library(&mut self, library: Library) {
        self.kits = library.list();
        self.library = Some(library);
    }

    /// Keeps the user's grooves in `grooves`; without it they can't be
    /// saved.
    pub fn set_grooves(&mut self, grooves: Grooves) {
        self.groove_list = grooves.list();
        self.grooves = Some(grooves);
    }

    /// The app went to the background - the screen locked, another app
    /// opened. Playing stops there unless Play with the screen off is on.
    pub fn backgrounded(&mut self) {
        if !self.screen_off {
            self.remote.stop();
        }
    }

    /// The kit the engine plays, as the Sound menu chose it.
    pub fn kit(&self) -> &Kit {
        &self.kit
    }

    /// The engine's remote, for what the session doesn't cover: the kit,
    /// the playing position.
    pub fn remote(&mut self) -> &mut Remote {
        &mut self.remote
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
        let mix = old.mix().snapshot();
        remote.mix().set_drums(mix.drums);
        remote.mix().set_drums_on(mix.drums_on);
        for channel in Channel::ALL {
            remote.mix().set_level(channel, mix.levels[channel.index()]);
            remote.mix().set_solo(channel, bit(mix.solo, channel));
            remote.mix().set_mute(channel, bit(mix.mute, channel));
        }
        remote.set_laps(self.laps.clone());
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
        let parts = &mut self.parts;
        let rng = &mut self.rng;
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
            Command::MetronomeSound => remote.set_click_sound(remote.click_sound().next()),
            Command::SoundPreset { preset } => self.choose_preset(preset.into()),
            Command::SoundKit { id } => self.choose_saved(id),
            Command::NewKit => self.open_editor(None),
            Command::EditKit { id } => self.open_editor(Some(id)),
            Command::KitFill { preset } => self.set_fill(preset.into()),
            Command::ClearSample { instrument, layer } => {
                self.change_sample(instrument.into(), layer, None);
            }
            Command::SaveKit { name } => self.save_kit(&name),
            Command::CancelKit => {
                self.editor = None;
                self.play_kit();
            }
            Command::DeleteKit { id } => self.delete_kit(id),
            Command::Subdivision { value } => remote.set_subdivision(value.into()),
            Command::View { view } => self.view = view,
            Command::Theme { theme } => self.theme = theme,
            Command::ScreenOff { on } => self.screen_off = on,
            Command::Language { language } => self.language = language,
            Command::RotationLock { rotation } => self.rotation_lock = rotation,
            Command::SaveGroove { name } => self.save_groove(&name),
            Command::OpenGroove { id } => self.open_saved(id),
            Command::DeleteGroove { id } => self.delete_groove(id),
            Command::BarSkip { play, skip } => remote.set_bar_skip(BarSkip::new(play, skip)),
            Command::BarSkipOff => remote.set_bar_skip(None),
            Command::Crash { rule } => remote.set_crash(rule.into()),
            Command::Fader { fader, position } => match fader {
                Fader::Drums => mix.set_drums(position),
                Fader::Metronome => mix.set_level(Channel::Metronome, position),
                Fader::Instrument(i) => mix.set_level(channel(i.into()), position),
            },
            Command::Solo { instrument } => {
                let channel = channel(instrument.into());
                mix.set_solo(channel, !bit(mix.snapshot().solo, channel));
            }
            Command::Mute { instrument } => {
                let channel = channel(instrument.into());
                mix.set_mute(channel, !bit(mix.snapshot().mute, channel));
            }
            Command::Bars { count } => self.change(|p| p.set_bars(count)),
            Command::Pulse { value } => self.change(|p| p.set_pulse(value.into())),
            Command::HiHatRandom => self.change(Parts::hi_hat_random),
            Command::HiHatRandomCount { count } => {
                self.change(|p| p.set_hi_hat_random_count(count));
            }
            Command::Density { percent } => self.change(|p| p.set_density(percent)),
            Command::HiHatAccents { accents } => {
                self.change(|p| p.hi_hat_accents = accents.into());
            }
            Command::Feel { feel } => self.change(|p| p.set_feel(feel.into())),
            Command::Accents { count } => {
                parts.set_accents(count, rng);
                self.rebuild();
            }
            Command::Ghosts { count } => self.change(|p| p.set_ghosts(count)),
            Command::GenerateGhosts => {
                parts.generate_ghosts(rng);
                self.rebuild();
            }
            Command::GhostRandom => self.change(Parts::ghost_random),
            Command::GhostRandomCount { count } => {
                self.change(|p| p.set_ghost_random_count(count));
            }
            Command::BaseKicks { count } => self.change(|p| p.set_base_kicks(count)),
            Command::GenerateBaseKicks => {
                parts.generate_base_kicks(rng);
                self.rebuild();
            }
            Command::ExtraKicks { count } => self.change(|p| p.set_extra_kicks(count)),
            Command::GenerateExtraKicks => {
                parts.generate_extra_kicks(rng);
                self.rebuild();
            }
        }
    }

    /// What the screen shows now.
    pub fn snapshot(&self) -> Snapshot {
        let remote = &self.remote;
        let parts = &self.parts;
        let mix = remote.mix().snapshot();
        let channel = |c: Channel| ChannelView {
            level: mix.levels[c.index()],
            solo: bit(mix.solo, c),
            mute: bit(mix.mute, c),
        };
        Snapshot {
            playing: remote.is_playing(),
            bpm: remote.bpm(),
            metronome: remote.metronome(),
            subdivision: remote.subdivision().into(),
            metronome_sound: remote.click_sound().into(),
            kit: self.snapshot_kit(),
            kits: self.kits.clone(),
            editor: self.editor.as_ref().map(|e| {
                let samples = |i: Instrument| e.kit.samples(i).into();
                EditorView {
                    editing: e.editing,
                    name: e.kit.name.clone(),
                    fill: e.kit.fill.into(),
                    hi_hat: samples(Instrument::HiHat),
                    snare: samples(Instrument::Snare),
                    kick: samples(Instrument::Kick),
                    crash: samples(Instrument::Crash),
                }
            }),
            kit_error: self.kit_error.clone(),
            grooves: self.groove_list.clone(),
            grooves_error: self.grooves_error.clone(),
            bars: parts.bars,
            view: self.view,
            theme: self.theme,
            screen_off: self.screen_off,
            language: self.language,
            rotation_lock: self.rotation_lock,
            bar_skip: remote.bar_skip().map(|s| BarSkipView {
                play: s.play(),
                skip: s.skip(),
            }),
            crash: remote.crash().into(),
            hi_hat: HiHatView {
                pulse: parts.pulse.into(),
                random: parts.hi_hat_random,
                random_count: parts.hi_hat_set.count(),
                random_index: parts.hi_hat_set.index(),
                density: parts.density,
                accents: parts.hi_hat_accents.into(),
            },
            snare: SnareView {
                feel: parts.feel.into(),
                accents: parts.accents,
                ghosts: parts.ghosts.count(),
                ghost_level: parts.ghosts.level(),
                ghost_random_count: parts.ghost_set.count(),
                ghost_random_index: parts.ghost_set.index(),
            },
            kick: KickView {
                base: parts.base_kicks,
                extra: parts.extra_kicks.count(),
                extra_level: parts.extra_kicks.level(),
            },
            mixer: MixerView {
                drums: mix.drums,
                drums_on: mix.drums_on,
                metronome: mix.levels[Channel::Metronome.index()],
                hi_hat: channel(Channel::HiHat),
                snare: channel(Channel::Snare),
                kick: channel(Channel::Kick),
            },
            ticks_per_beat: parts.time.ticks_per_beat(),
            ticks_per_bar: parts.time.ticks_per_bar(),
            laps: self
                .laps
                .iter()
                .map(|lap| {
                    lap.hits()
                        .iter()
                        .map(|h| HitView {
                            tick: h.tick,
                            instrument: h.instrument.into(),
                            kind: h.kind.into(),
                        })
                        .collect()
                })
                .collect(),
            notation: self.laps.iter().map(notation).collect(),
            limits: LIMITS,
        }
    }

    /// The groove playing, as a file to save: its hits, menus, bars, Bar
    /// skip, crash and tempo.
    pub fn groove(&self) -> GrooveFile {
        pack(
            self.remote.bpm(),
            self.remote.bar_skip(),
            self.remote.crash().into(),
            &self.parts,
            &self.laps,
        )
    }

    /// Opens a saved groove: its hits exactly as saved, its menus, bars,
    /// Bar skip, crash and tempo; it plays at once if playing. A file that
    /// doesn't check out changes nothing.
    pub fn open_groove(&mut self, file: &GrooveFile) -> Result<(), GrooveError> {
        let opened = file.unpack()?;
        self.parts = opened.parts;
        self.laps = opened.laps;
        self.remote.set_laps(self.laps.clone());
        self.remote.set_bpm(opened.bpm);
        self.remote.set_bar_skip(opened.bar_skip);
        self.remote.set_crash(opened.crash.into());
        Ok(())
    }

    /// Everything a launch should come back to, as a file: the groove,
    /// metronome, mixer, kit, theme and view.
    pub fn state(&self) -> StateFile {
        let remote = &self.remote;
        StateFile {
            version: STATE_VERSION,
            groove: self.groove(),
            metronome: MetronomeFile {
                on: remote.metronome(),
                subdivision: remote.subdivision().into(),
                sound: remote.click_sound().into(),
            },
            mixer: MixerFile::pack(&remote.mix().snapshot()),
            kit: self.snapshot_kit(),
            theme: self.theme,
            view: self.view,
            screen_off: self.screen_off,
            language: self.language,
            rotation_lock: self.rotation_lock,
        }
    }

    /// Comes back to where a launch left off. A groove that doesn't check
    /// out, or a saved kit that's gone, is left as it starts; the rest
    /// comes back anyway. Never starts playing.
    pub fn restore(&mut self, state: &StateFile) {
        let _ = self.open_groove(&state.groove);
        let remote = &self.remote;
        remote.set_metronome(state.metronome.on);
        remote.set_subdivision(state.metronome.subdivision.into());
        remote.set_click_sound(state.metronome.sound.into());
        let mix = remote.mix();
        for channel in Channel::ALL {
            mix.set_level(channel, state.mixer.levels[channel.index()].clamp(0.0, 1.0));
        }
        mix.set_drums(state.mixer.drums.clamp(0.0, 1.0));
        mix.set_drums_on(state.mixer.drums_on);
        for instrument in Instrument::ALL {
            let named = InstrumentName::from(instrument);
            mix.set_solo(instrument.into(), state.mixer.solo.contains(&named));
            mix.set_mute(instrument.into(), state.mixer.mute.contains(&named));
        }
        match state.kit {
            KitView::Preset(preset) => self.choose_preset(preset.into()),
            KitView::Saved(id) => self.choose_saved(id),
        }
        self.kit_error = None;
        self.theme = state.theme;
        self.view = state.view;
        self.screen_off = state.screen_off;
        self.language = state.language;
        self.rotation_lock = state.rotation_lock;
    }

    /// Where the notation shows the sound at `now`, a steady clock in
    /// seconds, and the kit's lights; `None` while stopped. Asked once a
    /// screen frame.
    pub fn playhead(&mut self, now: f64) -> Option<Playhead> {
        let remote = &self.remote;
        let lap = &self.laps[0];
        let per_second = remote.bpm() / 60.0 * f64::from(lap.time().ticks_per_beat());
        let tick = self.glide.at(remote.position(), now, per_second)?;
        let mut playhead = locate(tick, lap.len_ticks(), self.laps.len());
        let heard = gains(&remote.mix().snapshot());
        playhead.lit = lights(
            &self.laps,
            tick,
            per_second,
            remote.bar_skip(),
            remote.crash(),
            &heard,
        );
        playhead.blink = blink(tick, per_second, lap.time(), remote.subdivision());
        Some(playhead)
    }

    /// Gives the editor's kit a picked file, which plays at once. Without
    /// the editor open it does nothing. Decoded here, off the audio
    /// thread; a file that won't load leaves the kit as it was.
    pub fn set_sample(&mut self, instrument: Instrument, layer: Layer, sample: Sample) {
        self.kit_error = None;
        self.change_sample(instrument, layer, Some(sample));
    }

    /// Reports a picked file that couldn't be read, as one that wouldn't
    /// load.
    pub fn sample_failed(&mut self, instrument: Instrument, detail: String) {
        self.kit_error = Some(KitError::Load {
            instrument: instrument.into(),
            detail,
        });
    }

    fn change_sample(&mut self, instrument: Instrument, layer: Layer, sample: Option<Sample>) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let mut kit = editor.kit.clone();
        if kit.set(instrument, layer, sample).is_err() {
            self.kit_error = Some(KitError::NeedsNormal);
            return;
        }
        // Made whole: a louder file changes every file's level.
        match kit.build(self.kit.rate()) {
            Ok(built) => {
                editor.kit = kit;
                self.kit = built;
                send_kit(&mut self.remote, &self.kit);
            }
            Err((instrument, e)) => self.kit_error = Some(load_error(instrument, &e)),
        }
    }

    /// Plays the whole kit in `preset`'s style, also while playing.
    fn choose_preset(&mut self, preset: Preset) {
        if self.editor.is_none() && self.choice == Choice::Preset(preset) {
            return;
        }
        self.editor = None;
        self.choice = Choice::Preset(preset);
        self.play_kit();
    }

    fn choose_saved(&mut self, id: u32) {
        let Some(kit) = self.load(id) else { return };
        self.editor = None;
        self.choice = Choice::Saved {
            id,
            kit: Box::new(kit),
        };
        self.play_kit();
    }

    /// Opens the editor on the saved kit `editing`, or on a new kit filled
    /// with the preset playing now.
    fn open_editor(&mut self, editing: Option<u32>) {
        let kit = match editing {
            Some(id) => match self.load(id) {
                Some(kit) => kit,
                None => return,
            },
            None => UserKit::new(match &self.choice {
                Choice::Preset(preset) => *preset,
                Choice::Saved { kit, .. } => kit.fill,
            }),
        };
        self.editor = Some(Editor { editing, kit });
        self.play_kit();
    }

    fn set_fill(&mut self, preset: Preset) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        editor.kit.fill = preset;
        for instrument in Instrument::ALL {
            if editor.kit.samples(instrument).normal.is_none() {
                let rate = self.kit.rate();
                self.kit
                    .set(instrument, preset_sound(preset, instrument, rate));
            }
        }
        send_kit(&mut self.remote, &self.kit);
    }

    /// Saves the editor's kit, closes the editor and keeps the kit
    /// playing, now as the choice.
    fn save_kit(&mut self, name: &str) {
        let Some(editor) = &self.editor else { return };
        let name = name.trim();
        if name.is_empty() {
            self.kit_error = Some(KitError::NoName);
            return;
        }
        let mut kit = editor.kit.clone();
        kit.name = name.to_string();
        let saved = self
            .library
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |l| l.save(editor.editing, &kit));
        match saved {
            Ok(id) => {
                self.editor = None;
                self.choice = Choice::Saved {
                    id,
                    kit: Box::new(kit),
                };
                self.read_kits();
            }
            Err(e) => self.kit_error = Some(storage_error(&e)),
        }
    }

    /// Deletes a saved kit. Playing it, the preset it was filled from
    /// takes over; editing it, the editor's kit becomes a new one.
    fn delete_kit(&mut self, id: u32) {
        let deleted = self
            .library
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |l| l.delete(id));
        if let Err(e) = deleted {
            self.kit_error = Some(storage_error(&e));
            return;
        }
        self.read_kits();
        if let Some(editor) = &mut self.editor
            && editor.editing == Some(id)
        {
            editor.editing = None;
        }
        if let Choice::Saved { id: chosen, kit } = &self.choice
            && *chosen == id
        {
            self.choice = Choice::Preset(kit.fill);
            if self.editor.is_none() {
                self.play_kit();
            }
        }
    }

    /// Saves the groove playing under `name`, as a new saved groove.
    fn save_groove(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            self.grooves_error = Some(GroovesError::NoName);
            return;
        }
        let groove = self.groove();
        let saved = self
            .grooves
            .as_ref()
            .map_or_else(|| Err(no_folder("grooves")), |g| g.save(name, &groove));
        match saved {
            Ok(_) => self.read_grooves(),
            Err(e) => self.grooves_error = Some(grooves_error(&e)),
        }
    }

    /// Opens the saved groove `id`; one that's gone or doesn't check out
    /// changes nothing and says why.
    fn open_saved(&mut self, id: u32) {
        let loaded = self
            .grooves
            .as_ref()
            .map_or_else(|| Err(no_folder("grooves")), |g| g.load(id));
        let opened = loaded.map_err(|e| grooves_error(&e)).and_then(|file| {
            self.open_groove(&file).map_err(|e| GroovesError::Storage {
                detail: e.to_string(),
            })
        });
        if let Err(e) = opened {
            self.grooves_error = Some(e);
        }
    }

    fn delete_groove(&mut self, id: u32) {
        let deleted = self
            .grooves
            .as_ref()
            .map_or_else(|| Err(no_folder("grooves")), |g| g.delete(id));
        match deleted {
            Ok(()) => self.read_grooves(),
            Err(e) => self.grooves_error = Some(grooves_error(&e)),
        }
    }

    fn read_grooves(&mut self) {
        self.groove_list = self.grooves.as_ref().map(Grooves::list).unwrap_or_default();
    }

    fn snapshot_kit(&self) -> KitView {
        match &self.choice {
            Choice::Preset(preset) => KitView::Preset((*preset).into()),
            Choice::Saved { id, .. } => KitView::Saved(*id),
        }
    }

    fn load(&mut self, id: u32) -> Option<UserKit> {
        let loaded = self
            .library
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |l| l.load(id));
        loaded
            .map_err(|e| self.kit_error = Some(storage_error(&e)))
            .ok()
    }

    fn read_kits(&mut self) {
        self.kits = self.library.as_ref().map(Library::list).unwrap_or_default();
    }

    /// Makes the kit that should play now and sends it.
    fn play_kit(&mut self) {
        self.kit = self.make_kit(self.kit.rate());
        send_kit(&mut self.remote, &self.kit);
    }

    /// The editor's kit if it's open, else the choice, at `rate`. A file
    /// that won't load - it loaded before, so rarely - leaves the whole
    /// kit to its preset.
    fn make_kit(&mut self, rate: u32) -> Kit {
        let user = match (&self.editor, &self.choice) {
            (Some(editor), _) => &editor.kit,
            (None, Choice::Saved { kit, .. }) => kit.as_ref(),
            (None, Choice::Preset(preset)) => return preset_kit(*preset, rate),
        };
        user.build(rate).unwrap_or_else(|(instrument, e)| {
            self.kit_error = Some(load_error(instrument, &e));
            preset_kit(user.fill, rate)
        })
    }

    fn change(&mut self, f: impl FnOnce(&mut Parts)) {
        f(&mut self.parts);
        self.rebuild();
    }

    /// Builds the laps again and sends them; the engine plays them from
    /// the same place in the bar.
    fn rebuild(&mut self) {
        self.laps = self.parts.build_laps();
        self.remote.set_laps(self.laps.clone());
    }
}

/// Sends a copy of `kit`; the session keeps its own to change and send
/// again.
fn send_kit(remote: &mut Remote, kit: &Kit) {
    remote
        .set_kit(kit.clone())
        .expect("every kit is made at the output's rate");
}

fn load_error(instrument: Instrument, error: &dpg_samples::LoadError) -> KitError {
    KitError::Load {
        instrument: instrument.into(),
        detail: error.to_string(),
    }
}

fn storage_error(error: &io::Error) -> KitError {
    KitError::Storage {
        detail: error.to_string(),
    }
}

fn grooves_error(error: &io::Error) -> GroovesError {
    GroovesError::Storage {
        detail: error.to_string(),
    }
}

fn no_folder(what: &str) -> io::Error {
    io::Error::other(format!("no folder for {what}"))
}

fn channel(instrument: Instrument) -> Channel {
    instrument.into()
}

fn bit(bits: u8, channel: Channel) -> bool {
    bits & 1 << channel.index() != 0
}
