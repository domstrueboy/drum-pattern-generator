//! Grooves the user saved: a folder of them, a file each, named by id as
//! the kits' folders are. A file holds the name it was saved under and
//! the groove, hits and all.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::groove::GrooveFile;

#[cfg(test)]
#[path = "grooves_tests.rs"]
mod tests;

/// A saved groove as the Grooves menu lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
pub struct Grooves {
    dir: PathBuf,
}

impl Grooves {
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
    /// whole: a file beside it first, then moved into place.
    pub fn save(&self, name: &str, groove: &GrooveFile) -> io::Result<u32> {
        let id = self.ids().into_iter().max().map_or(1, |m| m + 1);
        let saved = Saved {
            name: name.to_string(),
            groove,
        };
        let json = serde_json::to_vec_pretty(&saved).map_err(io::Error::other)?;
        fs::create_dir_all(&self.dir)?;
        let new = self.dir.join(format!("{id}.new"));
        fs::write(&new, json)?;
        fs::rename(&new, self.file(id))?;
        Ok(id)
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
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        entries
            .filter_map(|e| {
                let path = e.ok()?.path();
                if path.extension()? != "json" {
                    return None;
                }
                Path::file_stem(&path)?.to_str()?.parse().ok()
            })
            .collect()
    }
}

fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}
