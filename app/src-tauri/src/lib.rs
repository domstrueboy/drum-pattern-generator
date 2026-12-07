//! The app's shell: opens the output, starts a session on it and passes
//! the UI's commands to it. Every command returns a fresh
//! snapshot; the UI only renders it. What a command does is
//! `dpg-session`'s.
//!
//! An output that is lost - a phone call, headphones pulled - is opened
//! again on the next command or refresh, and the session carries on in it.
//! Kits and grooves of the user's own are kept in the app's data folder;
//! a kit's files are picked and read here, in Rust, so the UI never
//! touches a file. So is where the last launch left off: read at launch,
//! written a moment after each change. On a phone, going to the
//! background stops playing if Settings asks for that.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dpg_engine::{Engine, Remote};
use dpg_hal::CpalOutput;
use dpg_session::{
    Command, GrooveFolder, InstrumentName, KitFolder, Layer, Playhead, Sample, Session, Snapshot,
    StateFile,
};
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
    /// The app's data folder - kits, grooves, the state - once known.
    data: Option<PathBuf>,
    /// Changed since the state was last written.
    dirty: bool,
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
                        if let Some(data) = &self.data {
                            attach(&mut session, data);
                        }
                        self.audio = Some(Audio { output, session });
                    }
                }
            }
            Err(e) => self.error = Some(e),
        }
    }
}

/// Gives the session its folders in `data` and comes back to where the
/// last launch left off, if it left a state this build reads; otherwise
/// the session starts fresh.
fn attach(session: &mut Session, data: &Path) {
    session.set_kit_folder(KitFolder::new(data.join("kits")));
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

/// Writes `text` to `path` whole: to a file beside it first, then moved
/// over it, so a crash mid-write leaves the old one.
fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = path.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, path)
}

/// How long after a change the state is written: a fader's drag is many
/// changes, written once.
const WRITE_EVERY: Duration = Duration::from_secs(1);

/// Writes the state a moment after it changes, off the UI's calls.
fn keep_state(handle: AppHandle) {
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

/// Runs `f` on the session, once the output is open, then reports the
/// state. `changes`: whether `f` may change what a launch comes back to.
fn with_session(app: State<App>, changes: bool, f: impl FnOnce(&mut Session, f64)) -> AppSnapshot {
    let now = app.started.elapsed().as_secs_f64();
    let mut shell = app.shell.lock().expect("no command panics holding it");
    shell.connect();
    shell.dirty |= changes;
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
    Ok(with_session(app, true, |session, _| match read {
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
        data: None,
        dirty: false,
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
            pick_sample
        ])
        .run(tauri::generate_context!())
        .expect("the window opens");
}
