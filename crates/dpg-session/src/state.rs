//! Where the last launch left off: the groove and everything around it -
//! metronome, mixer, kit, theme, view, settings, the rotation lock - as
//! one file the shell writes as things change and reads at launch. Only
//! playing isn't kept.

use dpg_engine::{CHANNELS, Channel, MixSettings};
use drum_patterns::Instrument;
use serde::{Deserialize, Serialize};

use crate::groove_file::{GrooveFile, upgrade};
use crate::names::{ClickSoundName, InstrumentName, SubdivisionName};
use crate::session::Session;
use crate::settings::{Corners, Language, Rotation, Theme, View};
use crate::snapshot::KitView;

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

/// The format this build writes, and the only one it reads.
pub const STATE_VERSION: u32 = 1;

/// The whole screen's state, as JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateFile {
    /// [`STATE_VERSION`] when written.
    pub version: u32,
    /// The groove on screen, tempo and all.
    pub groove: GrooveFile,
    /// The saved groove open; none in a state from before it was kept.
    #[serde(default)]
    pub open_groove: Option<u32>,
    /// The metronome.
    pub metronome: MetronomeFile,
    /// The faders, solo and mute.
    pub mixer: MixerFile,
    /// The kit chosen in the Sound menu.
    pub kit: KitView,
    /// The theme.
    pub theme: Theme,
    /// Round or square corners; round in a state from before they were kept.
    #[serde(default)]
    pub corners: Corners,
    /// Stacked or scrolled bars.
    pub view: View,
    /// Play with the screen off; on in a state from before it existed.
    #[serde(default = "on")]
    pub screen_off: bool,
    /// The screen's language.
    #[serde(default)]
    pub language: Language,
    /// Where the screen is held, `null` turning with the phone; portrait
    /// in a state from before it existed.
    #[serde(default = "portrait")]
    pub rotation_lock: Option<Rotation>,
}

fn on() -> bool {
    true
}

fn portrait() -> Option<Rotation> {
    Some(Rotation::Portrait)
}

/// The metronome's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetronomeFile {
    /// Clicking while playing.
    pub on: bool,
    /// Clicks a beat.
    pub subdivision: SubdivisionName,
    /// Its sound.
    pub sound: ClickSoundName,
}

/// The mixer, fader positions 0 to 1. The screen has no Drums fader -
/// the drums are as loud as the phone - so the engine's stays at its
/// default; one in a state from before is ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MixerFile {
    /// Each channel's fader: crash, hi-hat, snare, kick, metronome.
    pub levels: [f32; CHANNELS],
    /// The Drums toggle; on in a state from before it existed.
    #[serde(default = "on")]
    pub drums_on: bool,
    /// The drums soloed.
    pub solo: Vec<InstrumentName>,
    /// The drums muted.
    pub mute: Vec<InstrumentName>,
}

impl StateFile {
    /// As pretty JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a state always serializes")
    }

    /// Read from JSON, its groove brought up to this version; `None` if
    /// it isn't this version's state, so the launch starts fresh.
    pub fn from_json(json: &str) -> Option<Self> {
        let mut value: serde_json::Value = serde_json::from_str(json).ok()?;
        upgrade(value.get_mut("groove")?).ok()?;
        serde_json::from_value::<Self>(value)
            .ok()
            .filter(|s| s.version == STATE_VERSION)
    }
}

impl MixerFile {
    /// The mix as saved: the drums soloed and muted by name.
    pub(crate) fn pack(mix: &MixSettings) -> Self {
        let drums_where = |on: fn(&MixSettings, Channel) -> bool| {
            Instrument::ALL
                .into_iter()
                .filter(|&i| on(mix, i.into()))
                .map(InstrumentName::from)
                .collect()
        };
        Self {
            levels: mix.levels,
            drums_on: mix.drums_on,
            solo: drums_where(MixSettings::soloed),
            mute: drums_where(MixSettings::muted),
        }
    }

    /// The mix to play.
    pub(crate) fn unpack(&self) -> MixSettings {
        let bits = |drums: &[InstrumentName]| {
            Instrument::ALL
                .into_iter()
                .filter(|&i| drums.contains(&i.into()))
                .fold(0, |bits, i| bits | Channel::from(i).bit())
        };
        MixSettings {
            levels: self.levels,
            drums: MixSettings::DEFAULT.drums,
            drums_on: self.drums_on,
            solo: bits(&self.solo),
            mute: bits(&self.mute),
        }
    }
}

impl Session {
    /// Everything a launch should come back to, as a file: the groove,
    /// metronome, mixer, kit and the settings.
    pub fn state(&self) -> StateFile {
        let remote = &self.remote;
        StateFile {
            version: STATE_VERSION,
            groove: self.groove(),
            open_groove: self.open_id(),
            metronome: MetronomeFile {
                on: remote.metronome(),
                subdivision: remote.subdivision().into(),
                sound: remote.click_sound().into(),
            },
            mixer: MixerFile::pack(&remote.mix().snapshot()),
            kit: self.snapshot_kit(),
            theme: self.theme,
            corners: self.corners,
            view: self.view,
            screen_off: self.screen_off,
            language: self.language,
            rotation_lock: self.rotation_lock,
        }
    }

    /// Comes back to where a launch left off, the saved groove open
    /// with it if it's still there. A groove that doesn't check out, or a
    /// saved kit that's gone, is left as it starts; the rest comes back
    /// anyway. Never starts playing.
    pub fn restore(&mut self, state: &StateFile) {
        let open = state.open_groove.and_then(|id| self.reopen(id));
        let _ = self.open_groove(&state.groove);
        self.open = open;
        let remote = &self.remote;
        remote.set_metronome(state.metronome.on);
        remote.set_subdivision(state.metronome.subdivision.into());
        remote.set_click_sound(state.metronome.sound.into());
        remote.mix().set_all(&state.mixer.unpack());
        match state.kit {
            KitView::Preset(preset) => self.choose_preset(preset.into()),
            KitView::Saved(id) => self.choose_saved(id),
        }
        self.kit_error = None;
        self.theme = state.theme;
        self.corners = state.corners;
        self.view = state.view;
        self.screen_off = state.screen_off;
        self.language = state.language;
        self.rotation_lock = state.rotation_lock;
    }
}
