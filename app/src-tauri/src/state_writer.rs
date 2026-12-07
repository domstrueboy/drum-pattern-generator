//! Where the last launch left off: the session given its folders and
//! its state at launch, and the state written a moment after each change.

use std::path::{Path, PathBuf};
use std::time::Duration;

use dpg_session::{GrooveFolder, KitFolder, PresetEdits, Session, StateFile, write_whole};
use tauri::{AppHandle, Manager};

use crate::App;

/// Gives the session its folders in `data` and comes back to where the
/// last launch left off, if it left a state this build reads; otherwise
/// the session starts fresh.
pub(crate) fn attach(session: &mut Session, data: &Path) {
    session.set_kit_folder(KitFolder::new(data.join("kits")));
    session.set_preset_edits(PresetEdits::new(data.join("presets")));
    session.set_groove_folder(GrooveFolder::new(data.join("grooves")));
    let state = std::fs::read_to_string(state_file(data))
        .ok()
        .and_then(|json| StateFile::from_json(&json));
    if let Some(state) = state {
        session.restore(&state);
    }
}

fn state_file(data: &Path) -> PathBuf {
    data.join("state.json")
}

/// How long after a change the state is written: a fader's drag is many
/// changes, written once.
const WRITE_EVERY: Duration = Duration::from_secs(1);

/// Writes the state a moment after it changes, off the UI's calls.
pub(crate) fn keep_state(handle: AppHandle) {
    let mut written = String::new();
    loop {
        std::thread::sleep(WRITE_EVERY);
        let app = handle.state::<App>();
        let (json, path) = {
            let mut shell = app.shell.lock().expect("no command panics holding it");
            if !std::mem::take(&mut shell.dirty) {
                continue;
            }
            let (Some(data), Some(audio)) = (&shell.data, &shell.audio) else {
                continue;
            };
            (audio.session.state().to_json(), state_file(data))
        };
        if json != written && write_whole(&path, &json).is_ok() {
            written = json;
        }
    }
}
