//! The local kit: which files of the folder play which instrument. Laid
//! out for the dev test kit (the DP-2000 SSD5 render); edit [`FILES`] for
//! another.

use dpg_samples::{Kit, SampleFile, Sound};
use drum_patterns::Instrument;

/// Each instrument's normal sample and, if it has one, its ghost sample.
pub const FILES: [(Instrument, &str, Option<&str>); 4] = [
    (Instrument::Crash, "28_CRSH18_H.wav", None),
    (Instrument::HiHat, "17_HH_CL_H.wav", None),
    (Instrument::Snare, "03_SNR_H.wav", Some("06_SNR_GHST.wav")),
    (Instrument::Kick, "01_KICK_H.wav", None),
];

/// Loads the kit from `dir` at the output's `rate`, levelled together as
/// the app levels a kit of the user's.
pub fn load(dir: &str, rate: u32) -> Result<Kit, String> {
    let read = |name: &str| {
        let path = std::path::Path::new(dir).join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let mut bytes = Vec::new();
    for (_, normal, ghost) in FILES {
        bytes.push((read(normal)?, ghost.map(read).transpose()?));
    }
    let files = bytes
        .iter()
        .map(|(normal, ghost)| (wav(normal), ghost.as_deref().map(wav)));
    let sounds =
        Sound::load_together(files, rate).map_err(|(n, e)| format!("{}: {e}", FILES[n].1))?;
    let mut kit = Kit::new(rate);
    for ((instrument, _, _), sound) in FILES.into_iter().zip(sounds) {
        kit.set(instrument, sound);
    }
    Ok(kit)
}

fn wav(bytes: &[u8]) -> SampleFile<'_> {
    SampleFile {
        bytes,
        extension: Some("wav"),
    }
}
