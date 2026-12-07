//! The user's saved kits: a folder each, named by id, holding the kit's
//! `kit.json` and copies of its files, so the originals may go.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use drum_patterns::Instrument;
use serde::{Deserialize, Serialize};

use crate::id_folder::{ids, invalid, next_id};
use crate::names::{InstrumentName, PresetName};
use crate::user_kit::{Layer, NeedsNormal, Sample, UserKit};
use crate::whole_file::write_whole;

#[cfg(test)]
#[path = "kit_folder_tests.rs"]
mod tests;

/// A saved kit as the Sound menu lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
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

pub(crate) const MANIFEST: &str = "kit.json";

/// A folder of saved kits, one folder each, named by id.
#[derive(Debug, Clone)]
pub struct KitFolder {
    dir: PathBuf,
}

impl KitFolder {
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
        read_kit(&self.folder(id))
    }

    /// Saves `kit` as `id`, replacing what was there, or as a new kit with
    /// `None`. Returns its id.
    pub fn save(&self, id: Option<u32>, kit: &UserKit) -> io::Result<u32> {
        let id = id.unwrap_or_else(|| next_id(&self.ids()));
        write_kit(&self.dir, &id.to_string(), kit)?;
        Ok(id)
    }

    /// Names the kit saved as `id` anew; its files stay as they are.
    pub fn rename(&self, id: u32, name: &str) -> io::Result<()> {
        let mut manifest = self.manifest(id)?;
        manifest.name = name.to_string();
        let json = serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?;
        write_whole(&self.folder(id).join(MANIFEST), json)
    }

    /// Removes the kit saved as `id`.
    pub fn delete(&self, id: u32) -> io::Result<()> {
        fs::remove_dir_all(self.folder(id))
    }

    fn folder(&self, id: u32) -> PathBuf {
        self.dir.join(id.to_string())
    }

    fn manifest(&self, id: u32) -> io::Result<Manifest> {
        read_manifest(&self.folder(id))
    }

    /// The ids of the kit folders; other entries are ignored.
    fn ids(&self) -> Vec<u32> {
        ids(&self.dir, "")
    }
}

/// The kit kept in `folder`, files and all.
pub(crate) fn read_kit(folder: &Path) -> io::Result<UserKit> {
    let manifest = read_manifest(folder)?;
    let mut kit = UserKit::new(manifest.fill.into());
    kit.name = manifest.name;
    // Normal samples first: a ghost needs one beside it.
    let mut samples = manifest.samples;
    samples.sort_by_key(|s| s.layer == Layer::Ghost);
    for s in samples {
        let bytes = fs::read(folder.join(&s.file))?;
        kit.set(
            s.instrument.into(),
            s.layer,
            Some(Sample::new(s.name, bytes)),
        )
        .map_err(|NeedsNormal| invalid("a ghost sample without a normal one"))?;
    }
    Ok(kit)
}

/// Keeps `kit` in `dir`'s folder `name`, replacing what was there. The
/// old copy stays until the new one is whole.
pub(crate) fn write_kit(dir: &Path, name: &str, kit: &UserKit) -> io::Result<()> {
    let new = dir.join(format!("{name}.new"));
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
    let folder = dir.join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::rename(&new, &folder)
}

fn read_manifest(folder: &Path) -> io::Result<Manifest> {
    let json = fs::read(folder.join(MANIFEST))?;
    serde_json::from_slice(&json).map_err(invalid)
}

/// A name enum's JSON name, for file names that read like `kit.json`.
pub(crate) fn json_name(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .expect("name enums serialize as strings")
}
