//! The app's shell: opens the output, starts a session on it and passes
//! the UI's commands to it. Every command returns a fresh
//! snapshot; the UI only renders it. What a command does is
//! `dpg-session`'s.
//!
//! An output that is lost - a phone call, headphones pulled - is opened
//! again on the next command or refresh, and the session carries on in it.
//! Kits of the user's own are kept in the app's data folder; their files
//! are picked and read here, in Rust, so the UI never touches a file.

use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use dpg_engine::{Engine, Remote};
use dpg_hal::CpalOutput;
use dpg_session::{Command, InstrumentName, Layer, Library, Playhead, Sample, Session, Snapshot};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_fs::FsExt;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

/// The open output and the session driving it.
struct Audio {
    output: CpalOutput,
    session: Session,
}

/// The audio, once an output has opened, and the last reason one
/// couldn't. The mutex is for UI-side calls only; the audio thread never
/// sees it.
struct Shell {
    audio: Option<Audio>,
    error: Option<String>,
    /// Where kits are saved, once the app knows its data folder.
    kits: Option<std::path::PathBuf>,
}

/// The shell and the clock Tap tempo reads.
struct App {
    shell: Mutex<Shell>,
    started: Instant,
}

/// The session's state plus the output's.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct AppSnapshot {
    /// Why there's no sound, if there isn't.
    error: Option<String>,
    device: String,
    rate: u32,
    latency_ms: f64,
    xruns: u32,
    #[serde(flatten)]
    session: Option<Snapshot>,
}

/// Opens the default output with a new engine; the session gives it a kit.
fn open_output() -> Result<(CpalOutput, Remote), String> {
    let mut remote = None;
    let output = CpalOutput::open(|info| {
        let (engine, r) = Engine::new(info.rate);
        remote = Some(r);
        engine
    })
    .map_err(|e| e.to_string())?;
    // The session makes the kit and sends it.
    Ok((output, remote.expect("open built the engine")))
}

impl Shell {
    /// Opens an output if there's none or it was lost. The old one stays
    /// until a new one opens, so a failure is tried again next time.
    fn connect(&mut self) {
        let lost = self.audio.as_ref().is_some_and(|a| a.output.stats().lost());
        if self.audio.is_some() && !lost {
            return;
        }
        match open_output() {
            Ok((output, remote)) => {
                self.error = None;
                match &mut self.audio {
                    Some(audio) => {
                        audio.session.reconnect(remote);
                        audio.output = output;
                    }
                    None => {
                        let seed = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map_or(0, |d| d.as_secs());
                        let mut session = Session::new(remote, seed);
                        if let Some(dir) = &self.kits {
                            session.set_library(Library::new(dir));
                        }
                        self.audio = Some(Audio { output, session });
                    }
                }
            }
            Err(e) => self.error = Some(e),
        }
    }
}

/// Runs `f` on the session, once the output is open, then reports the
/// state.
fn with_session(app: State<App>, f: impl FnOnce(&mut Session, f64)) -> AppSnapshot {
    let now = app.started.elapsed().as_secs_f64();
    let mut shell = app.shell.lock().expect("no command panics holding it");
    shell.connect();
    let error = shell.error.clone();
    let Some(audio) = &mut shell.audio else {
        return AppSnapshot {
            error,
            ..AppSnapshot::default()
        };
    };
    f(&mut audio.session, now);
    let info = audio.output.info();
    let stats = audio.output.stats();
    AppSnapshot {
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
    with_session(app, |session, _| {
        session.remote().poll();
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
    with_session(app, |session, now| session.apply(command, now))
}

/// The audio files the picker offers.
const AUDIO: [&str; 5] = ["wav", "flac", "mp3", "m4a", "aac"];

/// Opens the system's picker and gives the kit editor the file chosen
/// for `instrument`'s `layer`. Async, so the picker waits off the main
/// thread, and the session is locked only to decode the file.
#[tauri::command]
async fn pick_sample(
    handle: AppHandle,
    app: State<'_, App>,
    instrument: InstrumentName,
    layer: Layer,
) -> Result<AppSnapshot, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    handle
        .dialog()
        .file()
        .add_filter("Audio", &AUDIO)
        .pick_file(move |path| {
            let _ = tx.send(path);
        });
    let picked = rx.recv().ok().flatten();
    let read = picked.map(|path| {
        let name = file_name(&path);
        handle.fs().read(path).map(|bytes| Sample::new(name, bytes))
    });
    Ok(with_session(app, |session, _| match read {
        None => {}
        Some(Ok(sample)) => session.set_sample(instrument.into(), layer, sample),
        Some(Err(e)) => session.sample_failed(instrument.into(), e.to_string()),
    }))
}

/// The name a picked file is shown under: a path's last part, or a
/// content link's - which on Android may be an id rather than the name.
fn file_name(path: &FilePath) -> String {
    let text = match path {
        FilePath::Path(p) => p.to_string_lossy().into_owned(),
        FilePath::Url(u) => percent_decode(u.path()),
    };
    text.rsplit(['/', '\\', ':'])
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or(&text)
        .to_string()
}

/// `%20` and the like back to the characters they stand for.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Starts the app: the audio first, then the window.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut shell = Shell {
        audio: None,
        error: None,
        kits: None,
    };
    shell.connect();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(App {
            shell: Mutex::new(shell),
            started: Instant::now(),
        })
        // The data folder is known only once the app is built.
        .setup(|app| {
            let dir = app.path().app_data_dir()?.join("kits");
            let state = app.state::<App>();
            let mut shell = state.shell.lock().expect("no command panics holding it");
            if let Some(audio) = &mut shell.audio {
                audio.session.set_library(Library::new(&dir));
            }
            shell.kits = Some(dir);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            send,
            playhead,
            pick_sample
        ])
        .run(tauri::generate_context!())
        .expect("the window opens");
}
