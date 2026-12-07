//! Picking a sample: the system's picker, and the file read here, in
//! Rust, so the UI never touches a file.

use dpg_session::{AppSnapshot, InstrumentName, Layer, Sample};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_fs::FsExt;

use crate::{App, with_session};

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;

/// The audio files the picker offers.
const AUDIO: [&str; 5] = ["wav", "flac", "mp3", "m4a", "aac"];

/// Opens the system's picker and gives the kit playing the file chosen
/// for `instrument`'s `layer`. Async, awaiting the picker without
/// holding a thread, and the session is locked only to decode the file.
#[tauri::command]
pub(crate) async fn pick_sample(
    handle: AppHandle,
    app: State<'_, App>,
    instrument: InstrumentName,
    layer: Layer,
) -> Result<AppSnapshot, String> {
    let (tx, mut rx) = tauri::async_runtime::channel(1);
    handle
        .dialog()
        .file()
        .add_filter("Audio", &AUDIO)
        .pick_file(move |path| {
            // Room for the one answer: never blocks the picker's thread.
            let _ = tx.try_send(path);
        });
    let picked = rx.recv().await.flatten();
    let read = picked.map(|path| {
        let name = picked_name(&path);
        handle.fs().read(path).map(|bytes| Sample::new(name, bytes))
    });
    Ok(with_session(app, true, |session, _| match read {
        None => {}
        Some(Ok(sample)) => session.set_sample(instrument.into(), layer, sample),
        Some(Err(e)) => session.sample_failed(instrument.into(), e.to_string()),
    }))
}

/// The name a picked file is shown under: on Android, the name the
/// system lists it under; otherwise, or if it has none, [`file_name`].
fn picked_name(path: &FilePath) -> String {
    #[cfg(target_os = "android")]
    if let FilePath::Url(url) = path
        && let Some(name) = crate::android_name::display_name(url.as_str())
    {
        return name;
    }
    file_name(path)
}

/// A path's last part, or a content link's - which on Android may be an
/// id rather than the name.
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
