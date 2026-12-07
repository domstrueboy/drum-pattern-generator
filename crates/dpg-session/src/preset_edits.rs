//! The presets the user edited: a folder each beside the saved kits,
//! named after the preset, holding a kit like a saved one with the preset
//! as its fill. The factory sounds are the app's own, so restoring a
//! preset is deleting its folder.

use std::fs;
use std::io;
use std::path::PathBuf;

use dpg_samples::Preset;

use crate::kit_folder::{MANIFEST, json_name, read_kit, write_kit};
use crate::names::PresetName;
use crate::user_kit::UserKit;

#[cfg(test)]
#[path = "preset_edits_tests.rs"]
mod tests;

/// A folder of edited presets, one folder each, named after the preset.
#[derive(Debug, Clone)]
pub struct PresetEdits {
    dir: PathBuf,
}

impl PresetEdits {
    /// The edits in `dir`; it is made on the first edit.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// The presets with edits, in the Sound menu's order.
    pub fn edited(&self) -> Vec<Preset> {
        Preset::ALL
            .into_iter()
            .filter(|&p| self.folder(p).join(MANIFEST).exists())
            .collect()
    }

    /// `preset` with its edits - its factory sounds where it has none.
    pub fn load(&self, preset: Preset) -> io::Result<UserKit> {
        let folder = self.folder(preset);
        if !folder.join(MANIFEST).exists() {
            return Ok(UserKit::new(preset));
        }
        let mut kit = read_kit(&folder)?;
        kit.fill = preset;
        Ok(kit)
    }

    /// Keeps `kit` as `preset`'s edits. A kit with no file left is the
    /// factory preset again, so its folder goes.
    pub fn save(&self, preset: Preset, kit: &UserKit) -> io::Result<()> {
        if kit.has_files() {
            let mut kit = kit.clone();
            kit.fill = preset;
            return write_kit(&self.dir, &name(preset), &kit);
        }
        let folder = self.folder(preset);
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        Ok(())
    }

    /// Every preset back to its factory sounds.
    pub fn restore(&self) -> io::Result<()> {
        if self.dir.exists() {
            fs::remove_dir_all(&self.dir)?;
        }
        Ok(())
    }

    fn folder(&self, preset: Preset) -> PathBuf {
        self.dir.join(name(preset))
    }
}

/// The preset's folder name, as `state.json` names it: `rock`, `hipHop`.
fn name(preset: Preset) -> String {
    json_name(&PresetName::from(preset))
}
