//! Grooves on the session: the one playing as a file, and the saved
//! grooves' folder - save, save over, open, delete. The saved groove last
//! opened or saved is kept as it was, to tell whether it has changed.

use std::io;

use crate::groove_file::{GrooveError, GrooveFile, pack};
use crate::groove_folder::GrooveFolder;
use crate::session::{Session, no_folder};
use crate::snapshot::{GroovesError, OpenGrooveView};

#[cfg(test)]
#[path = "session_grooves_tests.rs"]
mod tests;

/// The saved groove open: its id, and the groove as it was opened or
/// saved.
#[derive(Debug, Clone)]
pub(crate) struct Opened {
    id: u32,
    saved: GrooveFile,
}

impl Session {
    /// Keeps the user's grooves in `folder`; without it they can't be
    /// saved.
    pub fn set_groove_folder(&mut self, folder: GrooveFolder) {
        self.groove_list = folder.list();
        self.groove_folder = Some(folder);
    }

    /// The groove playing, as a file to save: its hits, menus, bars, Bar
    /// skip, crash, swing and tempo.
    pub fn groove(&self) -> GrooveFile {
        pack(
            self.remote.bpm(),
            self.remote.bar_skip(),
            self.remote.crash().into(),
            self.remote.swing(),
            &self.parts,
            &self.pattern,
        )
    }

    /// Opens a groove file: its hits exactly as saved, its menus, bars,
    /// Bar skip, crash, swing and tempo; it plays at once if playing. It
    /// isn't a saved groove, so none is open after it. A file that doesn't
    /// check out changes nothing.
    pub fn open_groove(&mut self, file: &GrooveFile) -> Result<(), GrooveError> {
        let opened = file.unpack()?;
        self.open = None;
        self.parts = opened.parts;
        self.pattern = opened.pattern;
        self.remote.set_pattern(self.pattern.clone());
        self.remote.set_bpm(opened.bpm);
        self.remote.set_bar_skip(opened.bar_skip);
        self.remote.set_crash(opened.crash.into());
        self.remote.set_swing(opened.swing);
        Ok(())
    }

    /// Saves the groove playing under `name`, as a new saved groove.
    pub(crate) fn save_groove(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            self.grooves_error = Some(GroovesError::NoName);
            return;
        }
        let groove = self.groove();
        let saved = self
            .groove_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("grooves")), |g| g.save(name, &groove));
        match saved {
            Ok(id) => {
                self.open = Some(Opened { id, saved: groove });
                self.read_grooves();
            }
            Err(e) => self.grooves_error = Some(grooves_error(&e)),
        }
    }

    /// Saves the groove playing over the saved groove `id`, which is open
    /// from then on.
    pub(crate) fn save_groove_over(&mut self, id: u32) {
        let groove = self.groove();
        let saved = self
            .groove_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("grooves")), |g| g.save_over(id, &groove));
        match saved {
            Ok(()) => self.open = Some(Opened { id, saved: groove }),
            Err(e) => self.grooves_error = Some(grooves_error(&e)),
        }
    }

    /// Opens the saved groove `id`; one that's gone or doesn't check out
    /// changes nothing and says why.
    pub(crate) fn open_saved(&mut self, id: u32) {
        let loaded = self
            .groove_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("grooves")), |g| g.load(id));
        let opened = loaded.map_err(|e| grooves_error(&e)).and_then(|file| {
            self.open_groove(&file).map_err(|e| GroovesError::Storage {
                detail: e.to_string(),
            })
        });
        match opened {
            Ok(()) => {
                self.open = Some(Opened {
                    id,
                    saved: self.groove(),
                });
            }
            Err(e) => self.grooves_error = Some(e),
        }
    }

    /// The saved groove `id` as it opens, if it does: kept by a launch to
    /// say whether the groove it comes back to has changed since.
    pub(crate) fn reopen(&mut self, id: u32) -> Option<Opened> {
        let file = self.groove_folder.as_ref()?.load(id).ok()?;
        self.open_groove(&file).ok()?;
        Some(Opened {
            id,
            saved: self.groove(),
        })
    }

    /// The saved groove open, if one is, as the state keeps it.
    pub(crate) fn open_id(&self) -> Option<u32> {
        self.open.as_ref().map(|o| o.id)
    }

    /// The saved groove open, if one is, and whether it has changed since
    /// it was opened or saved.
    pub(crate) fn open_view(&self) -> Option<OpenGrooveView> {
        self.open.as_ref().map(|o| OpenGrooveView {
            id: o.id,
            changed: self.groove() != o.saved,
        })
    }

    pub(crate) fn delete_groove(&mut self, id: u32) {
        let deleted = self
            .groove_folder
            .as_ref()
            .map_or_else(|| Err(no_folder("grooves")), |g| g.delete(id));
        match deleted {
            Ok(()) => {
                if self.open_id() == Some(id) {
                    self.open = None;
                }
                self.read_grooves();
            }
            Err(e) => self.grooves_error = Some(grooves_error(&e)),
        }
    }

    fn read_grooves(&mut self) {
        self.groove_list = self
            .groove_folder
            .as_ref()
            .map(GrooveFolder::list)
            .unwrap_or_default();
    }
}

fn grooves_error(error: &io::Error) -> GroovesError {
    GroovesError::Storage {
        detail: error.to_string(),
    }
}
