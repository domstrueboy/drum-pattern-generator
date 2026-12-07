//! Kits made from the user's own samples: a file or two for any
//! instrument, a preset for the rest, levelled together when built.

use std::path::Path;
use std::sync::Arc;

use dpg_samples::{Kit, LoadError, Preset, SampleFile, Sound, preset_sound};
use drum_patterns::Instrument;
use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "user_kit_tests.rs"]
mod tests;

/// Which of an instrument's two samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Layer {
    /// Played for normal hits and, louder, for accents.
    Normal,
    /// Played for ghost notes; needs a normal sample beside it.
    Ghost,
}

/// A picked audio file: the name it had and its bytes, kept so the sound
/// can be made again at another rate and saved.
#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    /// The file's name as the user knows it.
    pub name: String,
    /// The whole file.
    pub bytes: Arc<[u8]>,
}

impl Sample {
    /// A file named `name` holding `bytes`.
    pub fn new(name: impl Into<String>, bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            name: name.into(),
            bytes: bytes.into(),
        }
    }

    /// The name's extension, a hint for the decoder.
    pub(crate) fn extension(&self) -> Option<&str> {
        Path::new(&self.name).extension()?.to_str()
    }

    fn file(&self) -> SampleFile<'_> {
        SampleFile {
            bytes: &self.bytes,
            extension: self.extension(),
        }
    }
}

/// One instrument's files.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Samples {
    /// The normal sample; without it the preset plays.
    pub normal: Option<Sample>,
    /// The ghost sample.
    pub ghost: Option<Sample>,
}

/// A ghost sample was given to an instrument with no normal one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeedsNormal;

/// A kit of the user's own: a name, the preset filling the gaps, and
/// files for any instrument.
#[derive(Debug, Clone, PartialEq)]
pub struct UserKit {
    /// What the Sound menu lists it as.
    pub name: String,
    /// What plays for an instrument with no file.
    pub fill: Preset,
    samples: [Samples; 4],
}

impl UserKit {
    /// A kit with no files and no name: `fill` throughout.
    pub fn new(fill: Preset) -> Self {
        Self {
            name: String::new(),
            fill,
            samples: Default::default(),
        }
    }

    /// The instrument's files.
    pub fn samples(&self, instrument: Instrument) -> &Samples {
        &self.samples[instrument.index()]
    }

    /// Whether any instrument has a file; without one the kit is its fill.
    pub fn has_files(&self) -> bool {
        self.samples.iter().any(|s| s.normal.is_some())
    }

    /// Gives the instrument's `layer` the `sample`, or takes it away with
    /// `None`. Taking the normal sample away takes the ghost with it.
    pub fn set(
        &mut self,
        instrument: Instrument,
        layer: Layer,
        sample: Option<Sample>,
    ) -> Result<(), NeedsNormal> {
        let samples = &mut self.samples[instrument.index()];
        match layer {
            Layer::Normal => {
                if sample.is_none() {
                    samples.ghost = None;
                }
                samples.normal = sample;
            }
            Layer::Ghost if sample.is_some() && samples.normal.is_none() => {
                return Err(NeedsNormal);
            }
            Layer::Ghost => samples.ghost = sample,
        }
        Ok(())
    }

    /// The whole kit at `rate`, or the first instrument whose file won't
    /// load. The files are levelled as one, so a kit recorded together
    /// keeps its balance; the preset plays where there's no file.
    pub fn build(&self, rate: u32) -> Result<Kit, (Instrument, LoadError)> {
        let mut kit = Kit::new(rate);
        let mut own = Vec::new();
        for instrument in Instrument::ALL {
            let samples = self.samples(instrument);
            match &samples.normal {
                Some(normal) => own.push((instrument, normal, samples.ghost.as_ref())),
                None => kit.set(instrument, preset_sound(self.fill, instrument, rate)),
            }
        }
        let files = own
            .iter()
            .map(|(_, normal, ghost)| (normal.file(), ghost.map(Sample::file)));
        let sounds = Sound::load_together(files, rate).map_err(|(n, e)| (own[n].0, e))?;
        for ((instrument, ..), sound) in own.iter().zip(sounds) {
            kit.set(*instrument, sound);
        }
        Ok(kit)
    }
}
