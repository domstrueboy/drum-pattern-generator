//! A kit on disk, as saved kits and edited presets both keep it: a folder
//! holding `kit.json` and copies of the kit's files, so the originals may
//! go.

use std::fs;
use std::io;
use std::path::Path;

use drum_patterns::Instrument;
use serde::{Deserialize, Serialize};

use crate::id_folder::invalid;
use crate::names::{InstrumentName, PresetName};
use crate::user_kit::{Layer, NeedsNormal, Sample, UserKit};
use crate::whole_file::write_whole;

/// The file in a kit's folder that names the rest.
pub(crate) const MANIFEST: &str = "kit.json";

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

/// The name of the kit kept in `folder`, its files left unread.
pub(crate) fn read_name(folder: &Path) -> io::Result<String> {
    Ok(read_manifest(folder)?.name)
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

/// Names the kit kept in `folder` anew; its files stay as they are.
pub(crate) fn rename_kit(folder: &Path, name: &str) -> io::Result<()> {
    let mut manifest = read_manifest(folder)?;
    manifest.name = name.to_string();
    let json = serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?;
    write_whole(&folder.join(MANIFEST), json)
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
