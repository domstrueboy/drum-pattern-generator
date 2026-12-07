//! Sessions, generated audio files, throwaway folders and old file
//! formats shared by the tests.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use dpg_engine::Engine;
use dpg_samples::Preset;
use drum_patterns::Instrument;

use crate::command::Command;
use crate::session::Session;
use crate::snapshot::Snapshot;
use crate::user_kit::{Layer, Sample, UserKit};

/// A session over an engine that is never played - the remote's settings
/// are what's under test. `seed` decides its first groove.
pub fn session(seed: u64) -> (Session, Engine) {
    let (engine, remote) = Engine::new(48_000);
    (Session::new(remote, seed), engine)
}

/// Applies `commands` in order and returns what the screen shows then.
pub fn apply(session: &mut Session, commands: &[Command]) -> Snapshot {
    for command in commands {
        session.apply(command.clone(), 0.0);
    }
    session.snapshot()
}

/// A WAV file of a decaying sine at `hz`, peaking at half scale: 44.1
/// kHz, mono, 16-bit.
pub fn wav(hz: f32) -> Vec<u8> {
    wav_at(hz, 0.5)
}

/// [`wav`] peaking at `level`.
pub fn wav_at(hz: f32, level: f32) -> Vec<u8> {
    let rate = 44_100;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    for i in 0..rate / 5 {
        let t = i as f32 / rate as f32;
        let s = (2.0 * std::f32::consts::PI * hz * t).sin() * (-t * 20.0).exp();
        writer
            .write_sample((s * level * f32::from(i16::MAX)) as i16)
            .unwrap();
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

/// A folder of its own under the system's temp folder, removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    /// A fresh, not yet made, folder.
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("dpg-session-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        Self(path)
    }

    /// Where it is.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A groove's JSON turned back into version 1, as the 0.2.0 draft wrote
/// it: `laps` - the hits, then a lap holding only `later` - and the
/// hi-hat's Random as a set of 4 variants, `seed`, the third playing.
pub fn as_version_1(groove: &mut serde_json::Value, seed: u64, later: serde_json::Value) {
    let file = groove.as_object_mut().unwrap();
    file.insert("version".into(), 1.into());
    let hits = file.remove("hits").unwrap();
    file.insert("laps".into(), serde_json::json!([hits, later]));
    let parts = file["parts"].as_object_mut().unwrap();
    parts.remove("hiHatVariants");
    parts.insert("hiHatSet".into(), serde_json::json!([seed, 4, 2]));
    parts.insert("hiHatRandom".into(), true.into());
}

/// A picked file named `name`: a [`wav`] at `hz`.
pub fn sample(name: &str, hz: f32) -> Option<Sample> {
    Some(Sample::new(name, wav(hz)))
}

/// Electro throughout, a snare of its own with a ghost, and a kick.
pub fn studio_kit() -> UserKit {
    let mut kit = UserKit::new(Preset::Electro);
    kit.name = "Studio".into();
    kit.set(Instrument::Snare, Layer::Normal, sample("Snare.wav", 200.0))
        .unwrap();
    kit.set(Instrument::Snare, Layer::Ghost, sample("Ghost.WAV", 300.0))
        .unwrap();
    kit.set(Instrument::Kick, Layer::Normal, sample("kick", 60.0))
        .unwrap();
    kit
}
