//! The Sound menu's side of the session: the kit chosen, the user's saved
//! kits - a change to one kept as it's made - and making the kit the
//! engine plays.

use std::io;

use dpg_samples::{Kit, Preset, preset_sound};
use drum_patterns::Instrument;

use crate::kit_folder::KitFolder;
use crate::session::{Session, no_folder, send_kit};
use crate::snapshot::{KitError, KitView};
use crate::user_kit::{Layer, Sample, UserKit};

#[cfg(test)]
#[path = "session_kit_tests.rs"]
mod tests;

/// The kit chosen in the Sound menu.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Choice {
    Preset(Preset),
    /// A saved kit, its files held so it can be made again at a new rate.
    Saved {
        id: u32,
        kit: Box<UserKit>,
    },
}

/// The whole kit in one style, made at `rate` off the audio thread and
/// handed over whole.
pub(crate) fn preset_kit(preset: Preset, rate: u32) -> Kit {
    let mut kit = Kit::new(rate);
    for instrument in Instrument::ALL {
        kit.set(instrument, preset_sound(preset, instrument, rate));
    }
    kit
}

impl Session {
    /// Keeps the user's kits in `folder`; without one, none can be made.
    pub fn set_kit_folder(&mut self, folder: KitFolder) {
        self.kits = folder.list();
        self.kit_folder = Some(folder);
    }

    /// Gives the saved kit playing a picked file, which plays and is kept
    /// at once; with a preset playing it does nothing. Decoded here, off
    /// the audio thread; a file that won't load leaves the kit as it was.
    pub fn set_sample(&mut self, instrument: Instrument, layer: Layer, sample: Sample) {
        self.kit_error = None;
        self.change_sample(instrument, layer, Some(sample));
    }

    /// Reports a picked file that couldn't be read, as one that wouldn't
    /// load.
    pub fn sample_failed(&mut self, instrument: Instrument, detail: String) {
        self.kit_error = Some(KitError::Load {
            instrument: instrument.into(),
            detail,
        });
    }

    pub(crate) fn change_sample(
        &mut self,
        instrument: Instrument,
        layer: Layer,
        sample: Option<Sample>,
    ) {
        let Choice::Saved { kit, .. } = &self.choice else {
            return;
        };
        let mut kit = kit.as_ref().clone();
        if kit.set(instrument, layer, sample).is_err() {
            self.kit_error = Some(KitError::NeedsNormal);
            return;
        }
        self.keep(kit);
    }

    pub(crate) fn set_fill(&mut self, preset: Preset) {
        let Choice::Saved { kit, .. } = &self.choice else {
            return;
        };
        let mut kit = kit.as_ref().clone();
        kit.fill = preset;
        self.keep(kit);
    }

    /// Makes the saved kit playing `kit`: built whole - a louder file
    /// changes every file's level - then saved, then played. If either
    /// fails, the kit stays as it was and the error says why.
    fn keep(&mut self, kit: UserKit) {
        let Choice::Saved { id, .. } = self.choice else {
            return;
        };
        let built = match kit.build(self.kit.rate()) {
            Ok(built) => built,
            Err((instrument, e)) => {
                self.kit_error = Some(load_error(instrument, &e));
                return;
            }
        };
        if let Err(e) = self.save(Some(id), &kit) {
            self.kit_error = Some(storage_error(&e));
            return;
        }
        self.choice = Choice::Saved {
            id,
            kit: Box::new(kit),
        };
        self.kit = built;
        send_kit(&mut self.remote, &self.kit);
    }

    /// Plays the whole kit in `preset`'s style, also while playing.
    pub(crate) fn choose_preset(&mut self, preset: Preset) {
        if self.choice == Choice::Preset(preset) {
            return;
        }
        self.choice = Choice::Preset(preset);
        self.play_kit();
    }

    pub(crate) fn choose_saved(&mut self, id: u32) {
        let Some(kit) = self.load(id) else { return };
        self.choice = Choice::Saved {
            id,
            kit: Box::new(kit),
        };
        self.play_kit();
    }

    /// Saves a copy of the kit playing - a preset's as a kit with no
    /// files - named `name`, and makes the copy the choice. It sounds the
    /// same, so nothing is sent.
    pub(crate) fn copy_kit(&mut self, name: &str) {
        let Some(name) = given(name) else {
            self.kit_error = Some(KitError::NoName);
            return;
        };
        let mut kit = match &self.choice {
            Choice::Preset(preset) => UserKit::new(*preset),
            Choice::Saved { kit, .. } => kit.as_ref().clone(),
        };
        kit.name = name;
        match self.save(None, &kit) {
            Ok(id) => {
                self.choice = Choice::Saved {
                    id,
                    kit: Box::new(kit),
                };
                self.read_kits();
            }
            Err(e) => self.kit_error = Some(storage_error(&e)),
        }
    }

    pub(crate) fn rename_kit(&mut self, id: u32, name: &str) {
        let Some(name) = given(name) else {
            self.kit_error = Some(KitError::NoName);
            return;
        };
        let renamed = self
            .kit_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |f| f.rename(id, &name));
        if let Err(e) = renamed {
            self.kit_error = Some(storage_error(&e));
            return;
        }
        if let Choice::Saved { id: chosen, kit } = &mut self.choice
            && *chosen == id
        {
            kit.name = name;
        }
        self.read_kits();
    }

    /// Deletes a saved kit. Playing it, the preset it was filled from
    /// takes over.
    pub(crate) fn delete_kit(&mut self, id: u32) {
        let deleted = self
            .kit_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |f| f.delete(id));
        if let Err(e) = deleted {
            self.kit_error = Some(storage_error(&e));
            return;
        }
        self.read_kits();
        if let Choice::Saved { id: chosen, kit } = &self.choice
            && *chosen == id
        {
            self.choice = Choice::Preset(kit.fill);
            self.play_kit();
        }
    }

    /// The saved kit playing, if one is.
    pub(crate) fn saved_kit(&self) -> Option<&UserKit> {
        match &self.choice {
            Choice::Saved { kit, .. } => Some(kit),
            Choice::Preset(_) => None,
        }
    }

    pub(crate) fn snapshot_kit(&self) -> KitView {
        match &self.choice {
            Choice::Preset(preset) => KitView::Preset((*preset).into()),
            Choice::Saved { id, .. } => KitView::Saved(*id),
        }
    }

    fn save(&self, id: Option<u32>, kit: &UserKit) -> io::Result<u32> {
        self.kit_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |f| f.save(id, kit))
    }

    fn load(&mut self, id: u32) -> Option<UserKit> {
        let loaded = self
            .kit_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |f| f.load(id));
        loaded
            .map_err(|e| self.kit_error = Some(storage_error(&e)))
            .ok()
    }

    fn read_kits(&mut self) {
        self.kits = self
            .kit_folder
            .as_ref()
            .map(KitFolder::list)
            .unwrap_or_default();
    }

    /// Makes the kit that should play now and sends it.
    pub(crate) fn play_kit(&mut self) {
        self.kit = self.make_kit(self.kit.rate());
        send_kit(&mut self.remote, &self.kit);
    }

    /// The choice's kit at `rate`. A file that won't load - it loaded
    /// before, so rarely - leaves the whole kit to its preset.
    pub(crate) fn make_kit(&mut self, rate: u32) -> Kit {
        let user = match &self.choice {
            Choice::Saved { kit, .. } => kit.as_ref(),
            Choice::Preset(preset) => return preset_kit(*preset, rate),
        };
        user.build(rate).unwrap_or_else(|(instrument, e)| {
            self.kit_error = Some(load_error(instrument, &e));
            preset_kit(user.fill, rate)
        })
    }
}

/// A name as typed, trimmed; `None` if nothing's left.
fn given(name: &str) -> Option<String> {
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_string())
}

fn load_error(instrument: Instrument, error: &dpg_samples::LoadError) -> KitError {
    KitError::Load {
        instrument: instrument.into(),
        detail: error.to_string(),
    }
}

fn storage_error(error: &io::Error) -> KitError {
    KitError::Storage {
        detail: error.to_string(),
    }
}
