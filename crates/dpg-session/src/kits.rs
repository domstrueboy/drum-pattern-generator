//! Kits made from the user's own samples: a file or two for any
//! instrument, a preset for the rest. Saved in a folder of their own with
//! the files copied in, so the originals may go.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dpg_samples::{Kit, LoadError, Preset, SampleFile, Sound, preset_sound};
use drum_patterns::Instrument;
use serde::{Deserialize, Serialize};

use crate::names::{InstrumentName, PresetName};

#[cfg(test)]
#[path = "kits_tests.rs"]
mod tests;

/// Which of an instrument's two samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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
    fn extension(&self) -> Option<&str> {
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
        &self.samples[index(instrument)]
    }

    /// Gives the instrument's `layer` the `sample`, or takes it away with
    /// `None`. Taking the normal sample away takes the ghost with it.
    pub fn set(
        &mut self,
        instrument: Instrument,
        layer: Layer,
        sample: Option<Sample>,
    ) -> Result<(), NeedsNormal> {
        let samples = &mut self.samples[index(instrument)];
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

fn index(instrument: Instrument) -> usize {
    Instrument::ALL
        .iter()
        .position(|&i| i == instrument)
        .expect("ALL lists every instrument")
}

/// A saved kit as the Sound menu lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KitEntry {
    /// Its folder's name; never reused while the kit exists.
    pub id: u32,
    /// The name it was saved under.
    pub name: String,
}

/// `kit.json`: the kit with its files named, not held.
#[derive(Serialize, Deserialize)]
struct Manifest {
    name: String,
    fill: PresetName,
    samples: Vec<ManifestSample>,
}

#[derive(Serialize, Deserialize)]
struct ManifestSample {
    instrument: InstrumentName,
    layer: Layer,
    /// The name the user picked it under.
    name: String,
    /// The copy in the kit's folder.
    file: String,
}

const MANIFEST: &str = "kit.json";

/// A folder of saved kits, one folder each, named by id.
#[derive(Debug, Clone)]
pub struct Library {
    dir: PathBuf,
}

impl Library {
    /// The kits in `dir`; it is made on the first save.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Every kit that reads, oldest first. A damaged one is left out
    /// rather than hiding the rest.
    pub fn list(&self) -> Vec<KitEntry> {
        let mut kits: Vec<KitEntry> = self
            .ids()
            .into_iter()
            .filter_map(|id| {
                let manifest = self.manifest(id).ok()?;
                Some(KitEntry {
                    id,
                    name: manifest.name,
                })
            })
            .collect();
        kits.sort_by_key(|k| k.id);
        kits
    }

    /// The kit saved as `id`, files and all.
    pub fn load(&self, id: u32) -> io::Result<UserKit> {
        let manifest = self.manifest(id)?;
        let mut kit = UserKit::new(manifest.fill.into());
        kit.name = manifest.name;
        // Normal samples first: a ghost needs one beside it.
        let mut samples = manifest.samples;
        samples.sort_by_key(|s| s.layer == Layer::Ghost);
        for s in samples {
            let bytes = fs::read(self.folder(id).join(&s.file))?;
            kit.set(
                s.instrument.into(),
                s.layer,
                Some(Sample::new(s.name, bytes)),
            )
            .map_err(|NeedsNormal| invalid("a ghost sample without a normal one"))?;
        }
        Ok(kit)
    }

    /// Saves `kit` as `id`, replacing what was there, or as a new kit with
    /// `None`. Returns its id. The old copy stays until the new one is
    /// whole.
    pub fn save(&self, id: Option<u32>, kit: &UserKit) -> io::Result<u32> {
        let id = id.unwrap_or_else(|| self.ids().into_iter().max().map_or(1, |m| m + 1));
        let new = self.dir.join(format!("{id}.new"));
        if new.exists() {
            fs::remove_dir_all(&new)?;
        }
        fs::create_dir_all(&new)?;
        let mut samples = Vec::new();
        for instrument in Instrument::ALL {
            let s = kit.samples(instrument);
            for (layer, sample) in [(Layer::Normal, &s.normal), (Layer::Ghost, &s.ghost)] {
                let Some(sample) = sample else { continue };
                let name = InstrumentName::from(instrument);
                let mut file = format!("{}-{}", json_name(&name), json_name(&layer));
                if let Some(ext) = sample.extension() {
                    file = format!("{file}.{}", ext.to_ascii_lowercase());
                }
                fs::write(new.join(&file), &sample.bytes)?;
                samples.push(ManifestSample {
                    instrument: name,
                    layer,
                    name: sample.name.clone(),
                    file,
                });
            }
        }
        let manifest = Manifest {
            name: kit.name.clone(),
            fill: kit.fill.into(),
            samples,
        };
        let json = serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?;
        fs::write(new.join(MANIFEST), json)?;
        let folder = self.folder(id);
        if folder.exists() {
            fs::remove_dir_all(&folder)?;
        }
        fs::rename(&new, &folder)?;
        Ok(id)
    }

    /// Removes the kit saved as `id`.
    pub fn delete(&self, id: u32) -> io::Result<()> {
        fs::remove_dir_all(self.folder(id))
    }

    fn folder(&self, id: u32) -> PathBuf {
        self.dir.join(id.to_string())
    }

    fn manifest(&self, id: u32) -> io::Result<Manifest> {
        let json = fs::read(self.folder(id).join(MANIFEST))?;
        serde_json::from_slice(&json).map_err(|e| invalid(&e.to_string()))
    }

    /// The ids of the kit folders; other entries are ignored.
    fn ids(&self) -> Vec<u32> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        entries
            .filter_map(|e| e.ok()?.file_name().to_str()?.parse().ok())
            .collect()
    }
}

fn invalid(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.to_string())
}

/// A name enum's JSON name, for file names that read like `kit.json`.
fn json_name(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .expect("name enums serialize as strings")
}
