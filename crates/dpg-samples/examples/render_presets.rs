//! Writes every preset's sounds, and a short groove in each style, as WAV
//! files - to judge them by ear. Run with a folder under `samples/`:
//! `cargo run -p dpg-samples --example render_presets -- samples/presets`.

use std::path::{Path, PathBuf};

use dpg_samples::{Preset, preset_sound};
use drum_patterns::{HitKind, Instrument};

const RATE: u32 = 48_000;

fn main() {
    let dir: PathBuf = std::env::args_os()
        .nth(1)
        .expect("give the folder to write into")
        .into();
    std::fs::create_dir_all(&dir).expect("the folder can be made");
    for preset in Preset::ALL {
        for instrument in Instrument::ALL {
            let name = format!("{preset:?}-{instrument:?}.wav");
            write_wav(&dir.join(name), &sound(preset, instrument));
        }
        write_wav(&dir.join(format!("{preset:?}-groove.wav")), &groove(preset));
    }
    println!("Written to {}", dir.display());
}

fn sound(preset: Preset, instrument: Instrument) -> Vec<f32> {
    preset_sound(preset, instrument, RATE)
        .hit(HitKind::Normal)
        .0
        .to_vec()
}

/// Two bars at 100 BPM: 8ths on the hi-hat, the snare on 2 and 4, the kick
/// on 1 and the и of 2, the crash on the first 1.
fn groove(preset: Preset) -> Vec<f32> {
    let eighth = RATE as usize * 60 / 100 / 2;
    let mut out = vec![0f32; 16 * eighth + RATE as usize * 2];
    let mut add = |instrument, at: usize, gain: f32| {
        for (o, x) in out[at * eighth..]
            .iter_mut()
            .zip(sound(preset, instrument))
        {
            *o += x * gain;
        }
    };
    add(Instrument::Crash, 0, 0.35);
    for bar in [0, 8] {
        for e in 0..8 {
            add(Instrument::HiHat, bar + e, 0.3);
        }
        for e in [0, 3] {
            add(Instrument::Kick, bar + e, 0.7);
        }
        for e in [2, 6] {
            add(Instrument::Snare, bar + e, 0.55);
        }
    }
    let peak = out.iter().fold(1.0f32, |m, x| m.max(x.abs()));
    out.iter().map(|x| x / peak).collect()
}

fn write_wav(path: &Path, samples: &[f32]) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec).expect("the file can be written");
    for x in samples {
        let sample = (x.clamp(-1.0, 1.0) * 32_767.0) as i16;
        writer.write_sample(sample).expect("the file can be written");
    }
    writer.finalize().expect("the file can be written");
}
