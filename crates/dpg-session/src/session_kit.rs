//! The Sound menu's side of the session: the kit chosen, the kit editor,
//! the user's saved kits, and making the kit the engine plays.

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

/// The kit editor: the kit being made, and the saved kit it changes.
pub(crate) struct Editor {
    pub(crate) editing: Option<u32>,
    pub(crate) kit: UserKit,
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
    /// Keeps the user's kits in `folder`; without one they can be made
    /// and played but not saved.
    pub fn set_kit_folder(&mut self, folder: KitFolder) {
        self.kits = folder.list();
        self.kit_folder = Some(folder);
    }

    /// Gives the editor's kit a picked file, which plays at once. Without
    /// the editor open it does nothing. Decoded here, off the audio
    /// thread; a file that won't load leaves the kit as it was.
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
        let Some(editor) = &mut self.editor else {
            return;
        };
        let mut kit = editor.kit.clone();
        if kit.set(instrument, layer, sample).is_err() {
            self.kit_error = Some(KitError::NeedsNormal);
            return;
        }
        // Made whole: a louder file changes every file's level.
        match kit.build(self.kit.rate()) {
            Ok(built) => {
                editor.kit = kit;
                self.kit = built;
                send_kit(&mut self.remote, &self.kit);
            }
            Err((instrument, e)) => self.kit_error = Some(load_error(instrument, &e)),
        }
    }

    /// Plays the whole kit in `preset`'s style, also while playing.
    pub(crate) fn choose_preset(&mut self, preset: Preset) {
        if self.editor.is_none() && self.choice == Choice::Preset(preset) {
            return;
        }
        self.editor = None;
        self.choice = Choice::Preset(preset);
        self.play_kit();
    }

    pub(crate) fn choose_saved(&mut self, id: u32) {
        let Some(kit) = self.load(id) else { return };
        self.editor = None;
        self.choice = Choice::Saved {
            id,
            kit: Box::new(kit),
        };
        self.play_kit();
    }

    /// Opens the editor on the saved kit `editing`, or on a new kit filled
    /// with the preset playing now.
    pub(crate) fn open_editor(&mut self, editing: Option<u32>) {
        let kit = match editing {
            Some(id) => match self.load(id) {
                Some(kit) => kit,
                None => return,
            },
            None => UserKit::new(match &self.choice {
                Choice::Preset(preset) => *preset,
                Choice::Saved { kit, .. } => kit.fill,
            }),
        };
        self.editor = Some(Editor { editing, kit });
        self.play_kit();
    }

    pub(crate) fn set_fill(&mut self, preset: Preset) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        editor.kit.fill = preset;
        for instrument in Instrument::ALL {
            if editor.kit.samples(instrument).normal.is_none() {
                let rate = self.kit.rate();
                self.kit
                    .set(instrument, preset_sound(preset, instrument, rate));
            }
        }
        send_kit(&mut self.remote, &self.kit);
    }

    /// Saves the editor's kit, closes the editor and keeps the kit
    /// playing, now as the choice.
    pub(crate) fn save_kit(&mut self, name: &str) {
        let Some(editor) = &self.editor else { return };
        let name = name.trim();
        if name.is_empty() {
            self.kit_error = Some(KitError::NoName);
            return;
        }
        let mut kit = editor.kit.clone();
        kit.name = name.to_string();
        let saved = self
            .kit_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |l| l.save(editor.editing, &kit));
        match saved {
            Ok(id) => {
                self.editor = None;
                self.choice = Choice::Saved {
                    id,
                    kit: Box::new(kit),
                };
                self.read_kits();
            }
            Err(e) => self.kit_error = Some(storage_error(&e)),
        }
    }

    /// Deletes a saved kit. Playing it, the preset it was filled from
    /// takes over; editing it, the editor's kit becomes a new one.
    pub(crate) fn delete_kit(&mut self, id: u32) {
        let deleted = self
            .kit_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |l| l.delete(id));
        if let Err(e) = deleted {
            self.kit_error = Some(storage_error(&e));
            return;
        }
        self.read_kits();
        if let Some(editor) = &mut self.editor
            && editor.editing == Some(id)
        {
            editor.editing = None;
        }
        if let Choice::Saved { id: chosen, kit } = &self.choice
            && *chosen == id
        {
            self.choice = Choice::Preset(kit.fill);
            if self.editor.is_none() {
                self.play_kit();
            }
        }
    }

    pub(crate) fn snapshot_kit(&self) -> KitView {
        match &self.choice {
            Choice::Preset(preset) => KitView::Preset((*preset).into()),
            Choice::Saved { id, .. } => KitView::Saved(*id),
        }
    }

    fn load(&mut self, id: u32) -> Option<UserKit> {
        let loaded = self
            .kit_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("kits")), |l| l.load(id));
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

    /// The editor's kit if it's open, else the choice, at `rate`. A file
    /// that won't load - it loaded before, so rarely - leaves the whole
    /// kit to its preset.
    pub(crate) fn make_kit(&mut self, rate: u32) -> Kit {
        let user = match (&self.editor, &self.choice) {
            (Some(editor), _) => &editor.kit,
            (None, Choice::Saved { kit, .. }) => kit.as_ref(),
            (None, Choice::Preset(preset)) => return preset_kit(*preset, rate),
        };
        user.build(rate).unwrap_or_else(|(instrument, e)| {
            self.kit_error = Some(load_error(instrument, &e));
            preset_kit(user.fill, rate)
        })
    }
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
