//! Grooves the user saved: a folder of them, a file each, named by id as
//! the kits' folders are. A file holds the name it was saved under and
//! the groove, hits and all.

use std::fs;
use std::io;
use std::path::PathBuf;

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::groove_file::GrooveFile;
use crate::id_folder::{ids, invalid, next_id};
use crate::whole_file::write_whole;

#[cfg(test)]
#[path = "groove_folder_tests.rs"]
mod tests;

/// A saved groove as the Grooves menu lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub struct GrooveEntry {
    /// Its file's name; never reused while the groove exists.
    pub id: u32,
    /// The name it was saved under.
    pub name: String,
}

/// A saved groove's file.
#[derive(Serialize, Deserialize)]
struct Saved<G> {
    name: String,
    groove: G,
}

/// A folder of saved grooves, `{id}.json` each.
#[derive(Debug, Clone)]
pub struct GrooveFolder {
    dir: PathBuf,
}

impl GrooveFolder {
    /// The grooves in `dir`; it is made on the first save.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Every groove with a name that reads, oldest first. One damaged
    /// further in is listed and says so when opened.
    pub fn list(&self) -> Vec<GrooveEntry> {
        let mut grooves: Vec<GrooveEntry> = self
            .ids()
            .into_iter()
            .filter_map(|id| {
                let json = fs::read(self.file(id)).ok()?;
                let saved: Saved<IgnoredAny> = serde_json::from_slice(&json).ok()?;
                Some(GrooveEntry {
                    id,
                    name: saved.name,
                })
            })
            .collect();
        grooves.sort_by_key(|g| g.id);
        grooves
    }

    /// The groove saved as `id`, read but not yet checked: opening it
    /// does that.
    pub fn load(&self, id: u32) -> io::Result<GrooveFile> {
        let json = fs::read_to_string(self.file(id))?;
        let saved: Saved<serde_json::Value> = serde_json::from_str(&json).map_err(invalid)?;
        GrooveFile::from_json(&saved.groove.to_string()).map_err(invalid)
    }

    /// Saves `groove` as a new groove named `name`; returns its id. Written
    /// whole, so a crash leaves no half a groove.
    pub fn save(&self, name: &str, groove: &GrooveFile) -> io::Result<u32> {
        let id = next_id(&self.ids());
        let saved = Saved {
            name: name.to_string(),
            groove,
        };
        let json = serde_json::to_vec_pretty(&saved).map_err(io::Error::other)?;
        write_whole(&self.file(id), json)?;
        Ok(id)
    }

    /// Saves `groove` over the groove saved as `id`, under the name it
    /// has. One that's gone stays gone.
    pub fn save_over(&self, id: u32, groove: &GrooveFile) -> io::Result<()> {
        let json = fs::read(self.file(id))?;
        let old: Saved<IgnoredAny> = serde_json::from_slice(&json).map_err(invalid)?;
        let saved = Saved {
            name: old.name,
            groove,
        };
        let json = serde_json::to_vec_pretty(&saved).map_err(io::Error::other)?;
        write_whole(&self.file(id), json)
    }

    /// Removes the groove saved as `id`.
    pub fn delete(&self, id: u32) -> io::Result<()> {
        fs::remove_file(self.file(id))
    }

    fn file(&self, id: u32) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    /// The ids of the groove files; other entries are ignored.
    fn ids(&self) -> Vec<u32> {
        ids(&self.dir, ".json")
    }
}
