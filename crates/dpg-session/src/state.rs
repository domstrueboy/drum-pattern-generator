//! Where the last launch left off: the groove and everything around it -
//! metronome, mixer, kit, theme, view, settings, the rotation lock - as
//! one file the shell writes as things change and reads at launch. Only
//! playing isn't kept.

use dpg_engine::{CHANNELS, Channel, MixSettings};
use drum_patterns::Instrument;
use serde::{Deserialize, Serialize};

use crate::groove::{GrooveFile, upgrade};
use crate::names::{ClickSoundName, InstrumentName, SubdivisionName};
use crate::session::{Language, Rotation, Theme, View};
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
    /// The metronome.
    pub metronome: MetronomeFile,
    /// The faders, solo and mute.
    pub mixer: MixerFile,
    /// The kit chosen in the Sound menu.
    pub kit: KitView,
    /// The theme.
    pub theme: Theme,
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

/// The mixer, fader positions 0 to 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MixerFile {
    /// Each channel's fader: crash, hi-hat, snare, kick, metronome.
    pub levels: [f32; CHANNELS],
    /// The Drums fader.
    pub drums: f32,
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
    pub(crate) fn pack(mix: &MixSettings) -> Self {
        let drums_in = |bits: u8| {
            Instrument::ALL
                .into_iter()
                .filter(|&i| bits & 1 << Channel::from(i).index() != 0)
                .map(InstrumentName::from)
                .collect()
        };
        Self {
            levels: mix.levels,
            drums: mix.drums,
            drums_on: mix.drums_on,
            solo: drums_in(mix.solo),
            mute: drums_in(mix.mute),
        }
    }
}
