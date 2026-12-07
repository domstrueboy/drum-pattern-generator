//! The Sound menu's side of the session: the kit chosen - a preset,
//! maybe edited, or one of the user's saved kits - a change to it kept as
//! it's made, and making the kit the engine plays.

use std::io;

use dpg_samples::{Kit, Preset, preset_sound};
use drum_patterns::Instrument;

use crate::kit_folder::KitFolder;
use crate::preset_edits::PresetEdits;
use crate::session::{Session, no_folder, send_kit};
use crate::snapshot::{KitError, KitView};
use crate::user_kit::{Layer, Sample, UserKit};

#[cfg(test)]
#[path = "session_kit_tests.rs"]
mod tests;

/// Where the kit chosen is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// A preset; its edits, if it has any, among the preset edits.
    Preset(Preset),
    /// A saved kit, by id.
    Saved(u32),
}

/// The kit chosen in the Sound menu, its files held so it can be made
/// again at a new rate.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Choice {
    pub(crate) place: Place,
    pub(crate) kit: Box<UserKit>,
}

impl Choice {
    /// `preset` with its factory sounds.
    pub(crate) fn factory(preset: Preset) -> Self {
        Self {
            place: Place::Preset(preset),
            kit: Box::new(UserKit::new(preset)),
        }
    }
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

    /// Keeps the presets' edits in `edits`; without them, a preset can't
    /// be edited. A preset playing plays its edits from here on.
    pub fn set_preset_edits(&mut self, edits: PresetEdits) {
        self.edited = edits.edited();
        self.preset_edits = Some(edits);
        if let Place::Preset(preset) = self.choice.place {
            let kit = self.load_edits(preset);
            if *self.choice.kit != kit {
                *self.choice.kit = kit;
                self.play_kit();
            }
        }
    }

    /// Gives the kit playing - a preset too - a picked file, which plays
    /// and is kept at once. Decoded here, off the audio thread; a file
    /// that won't load leaves the kit as it was.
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
        let mut kit = self.choice.kit.as_ref().clone();
        if kit.set(instrument, layer, sample).is_err() {
            self.kit_error = Some(KitError::NeedsNormal);
            return;
        }
        self.keep(kit);
    }

    /// A saved kit's fill; a preset fills its own gaps.
    pub(crate) fn set_fill(&mut self, preset: Preset) {
        if let Place::Preset(_) = self.choice.place {
            return;
        }
        let mut kit = self.choice.kit.as_ref().clone();
        kit.fill = preset;
        self.keep(kit);
    }

    /// Makes the kit playing `kit`: built whole - a louder file changes
    /// every file's level - then kept, then played. If either fails, the
    /// kit stays as it was and the error says why.
    fn keep(&mut self, kit: UserKit) {
        let built = match kit.build(self.kit.rate()) {
            Ok(built) => built,
            Err((instrument, e)) => {
                self.kit_error = Some(load_error(instrument, &e));
                return;
            }
        };
        let kept = match self.choice.place {
            Place::Saved(id) => self.save(Some(id), &kit).map(drop),
            Place::Preset(preset) => self.edit_preset(preset, &kit),
        };
        if let Err(e) = kept {
            self.kit_error = Some(storage_error(&e));
            return;
        }
        *self.choice.kit = kit;
        self.kit = built;
        send_kit(&mut self.remote, &self.kit);
    }

    /// Plays the whole kit in `preset`'s style, its edits over it, also
    /// while playing.
    pub(crate) fn choose_preset(&mut self, preset: Preset) {
        if self.choice.place == Place::Preset(preset) {
            return;
        }
        self.choice = Choice {
            place: Place::Preset(preset),
            kit: Box::new(self.load_edits(preset)),
        };
        self.play_kit();
    }

    pub(crate) fn choose_saved(&mut self, id: u32) {
        let Some(kit) = self.load(id) else { return };
        self.choice = Choice {
            place: Place::Saved(id),
            kit: Box::new(kit),
        };
        self.play_kit();
    }

    /// Saves a copy of the kit playing - a preset's with its edits, if
    /// any - named `name`, and makes the copy the choice. It sounds the
    /// same, so nothing is sent.
    pub(crate) fn copy_kit(&mut self, name: &str) {
        let Some(name) = given(name) else {
            self.kit_error = Some(KitError::NoName);
            return;
        };
        let mut kit = self.choice.kit.as_ref().clone();
        kit.name = name;
        match self.save(None, &kit) {
            Ok(id) => {
                self.choice = Choice {
                    place: Place::Saved(id),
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
        if self.choice.place == Place::Saved(id) {
            self.choice.kit.name = name;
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
        if self.choice.place == Place::Saved(id) {
            self.choose_preset(self.choice.kit.fill);
        }
    }

    /// Every preset back to its factory sounds, the one playing too.
    pub(crate) fn restore_presets(&mut self) {
        let restored = self
            .preset_edits
            .as_ref()
            .map_or_else(|| Err(no_folder("presets")), PresetEdits::restore);
        self.edited = self
            .preset_edits
            .as_ref()
            .map(PresetEdits::edited)
            .unwrap_or_default();
        if let Err(e) = restored {
            self.kit_error = Some(storage_error(&e));
            return;
        }
        if let Place::Preset(preset) = self.choice.place
            && self.choice.kit.has_files()
        {
            self.choice = Choice::factory(preset);
            self.play_kit();
        }
    }

    pub(crate) fn snapshot_kit(&self) -> KitView {
        match self.choice.place {
            Place::Preset(preset) => KitView::Preset(preset.into()),
            Place::Saved(id) => KitView::Saved(id),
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

    /// Keeps `kit` as `preset`'s edits and reads which are edited again.
    fn edit_preset(&mut self, preset: Preset, kit: &UserKit) -> io::Result<()> {
        let edits = self
            .preset_edits
            .as_ref()
            .ok_or_else(|| no_folder("presets"))?;
        edits.save(preset, kit)?;
        self.edited = edits.edited();
        Ok(())
    }

    /// `preset` with its edits. Edits that won't read leave it as the
    /// factory made it, and the error says why.
    fn load_edits(&mut self, preset: Preset) -> UserKit {
        let Some(edits) = &self.preset_edits else {
            return UserKit::new(preset);
        };
        edits.load(preset).unwrap_or_else(|e| {
            self.kit_error = Some(storage_error(&e));
            UserKit::new(preset)
        })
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
    /// before, so rarely - leaves the whole kit to its fill.
    pub(crate) fn make_kit(&mut self, rate: u32) -> Kit {
        let user = &self.choice.kit;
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
