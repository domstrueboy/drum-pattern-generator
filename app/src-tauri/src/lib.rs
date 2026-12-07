//! The app's shell: opens the output, starts a session on it and passes
//! the UI's commands to it. Every command returns a fresh snapshot; the
//! UI only renders it. What a command does is `dpg-session`'s.
//!
//! The output and reopening it when lost are in `output`, where the last
//! launch left off in `state_writer`, picking a sample in `picker`. On a
//! phone, going to the background stops playing if Settings asks for
//! that.

#[cfg(target_os = "android")]
mod android_name;
mod output;
mod picker;
mod state_writer;

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use dpg_session::{AppSnapshot, Command, Playhead, Session};
use tauri::{Manager, State};

use crate::output::Audio;
use crate::state_writer::{attach, keep_state};

/// The audio, once an output has opened, and the last reason one
/// couldn't. The mutex is for UI-side calls only; the audio thread never
/// sees it.
pub(crate) struct Shell {
    audio: Option<Audio>,
    error: Option<String>,
    /// The app's data folder - kits, grooves, the state - once known.
    data: Option<PathBuf>,
    /// Changed since the state was last written.
    dirty: bool,
    /// The last snapshot's number.
    seq: u32,
}

/// The shell and the clock Tap tempo reads.
pub(crate) struct App {
    pub(crate) shell: Mutex<Shell>,
    pub(crate) started: Instant,
}

/// Runs `f` on the session, once the output is open, then reports the
/// state. `changes`: whether `f` may change what a launch comes back to.
pub(crate) fn with_session(
    app: State<App>,
    changes: bool,
    f: impl FnOnce(&mut Session, f64),
) -> AppSnapshot {
    let now = app.started.elapsed().as_secs_f64();
    let mut shell = app.shell.lock().expect("no command panics holding it");
    shell.connect();
    shell.dirty |= changes;
    shell.seq = shell.seq.wrapping_add(1);
    let (seq, error) = (shell.seq, shell.error.clone());
    let Some(audio) = &mut shell.audio else {
        return AppSnapshot {
            seq,
            error,
            ..AppSnapshot::default()
        };
    };
    f(&mut audio.session, now);
    let info = audio.output.info();
    let stats = audio.output.stats();
    AppSnapshot {
        seq,
        error: error.or_else(|| {
            stats
                .lost()
                .then(|| "The audio output was lost".to_string())
        }),
        device: info.device.clone(),
        rate: info.rate,
        latency_ms: stats.latency() * 1000.0,
        xruns: stats.xruns(),
        session: Some(audio.session.snapshot()),
    }
}

#[tauri::command]
fn snapshot(app: State<App>) -> AppSnapshot {
    with_session(app, false, |session, _| {
        session.poll();
    })
}

/// Where the notation's line is: asked once a screen frame while playing,
/// so it skips the snapshot and reopening a lost output.
#[tauri::command]
fn playhead(app: State<App>) -> Option<Playhead> {
    let now = app.started.elapsed().as_secs_f64();
    let mut shell = app.shell.lock().expect("no command panics holding it");
    shell.audio.as_mut()?.session.playhead(now)
}

#[tauri::command]
fn send(app: State<App>, command: Command) -> AppSnapshot {
    with_session(app, true, |session, now| session.apply(command, now))
}

/// Starts the app: the audio first, then the window.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut shell = Shell {
        audio: None,
        error: None,
        data: None,
        dirty: false,
        seq: 0,
    };
    shell.connect();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(App {
            shell: Mutex::new(shell),
            started: Instant::now(),
        })
        // The data folder is known only once the app is built: the kits,
        // the grooves and the last launch's state are read before the UI
        // asks.
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let state = app.state::<App>();
            let mut shell = state.shell.lock().expect("no command panics holding it");
            if let Some(audio) = &mut shell.audio {
                attach(&mut audio.session, &data);
            }
            shell.data = Some(data);
            let handle = app.handle().clone();
            std::thread::spawn(move || keep_state(handle));
            Ok(())
        })
        .on_window_event(|window, event| {
            // A desktop window never goes to the background this way.
            #[cfg(mobile)]
            if let tauri::WindowEvent::Suspended = event {
                let app = window.state::<App>();
                let mut shell = app.shell.lock().expect("no command panics holding it");
                if let Some(audio) = &mut shell.audio {
                    audio.session.backgrounded();
                }
            }
            #[cfg(not(mobile))]
            let _ = (window, event);
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            send,
            playhead,
            picker::pick_sample
        ])
        .run(tauri::generate_context!())
        .expect("the window opens");
}
