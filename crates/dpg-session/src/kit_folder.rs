//! The user's saved kits: a folder each, named by id, each a kit as
//! `kit_files` keeps it.

use std::fs;
use std::io;
use std::path::PathBuf;

use serde::Serialize;

use crate::id_folder::{ids, next_id};
use crate::kit_files::{read_kit, read_name, rename_kit, write_kit};
use crate::user_kit::UserKit;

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
                let name = read_name(&self.folder(id)).ok()?;
                Some(KitEntry { id, name })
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
        rename_kit(&self.folder(id), name)
    }

    /// Removes the kit saved as `id`.
    pub fn delete(&self, id: u32) -> io::Result<()> {
        fs::remove_dir_all(self.folder(id))
    }

    fn folder(&self, id: u32) -> PathBuf {
        self.dir.join(id.to_string())
    }

    /// The ids of the kit folders; other entries are ignored.
    fn ids(&self) -> Vec<u32> {
        ids(&self.dir, "")
    }
}
