use drum_patterns::Instrument;

use super::*;
use crate::test_util::{TempDir, studio_kit};
use crate::user_kit::Layer;

#[test]
fn an_edited_preset_loads_with_its_files_and_its_own_fill() {
    let dir = TempDir::new();
    let edits = PresetEdits::new(dir.path());
    assert_eq!(edits.edited(), [], "no folder yet, no edits");
    assert_eq!(
        edits.load(Preset::Jazz).unwrap(),
        UserKit::new(Preset::Jazz)
    );
    edits.save(Preset::Jazz, &studio_kit()).unwrap();
    assert_eq!(edits.edited(), [Preset::Jazz]);
    let jazz = edits.load(Preset::Jazz).unwrap();
    assert_eq!(jazz.fill, Preset::Jazz, "a preset fills its own gaps");
    assert_eq!(
        jazz.samples(Instrument::Snare),
        studio_kit().samples(Instrument::Snare)
    );
    assert!(dir.path().join("jazz").join("kit.json").exists());
}

#[test]
fn a_preset_with_no_file_left_is_the_factory_one() {
    let dir = TempDir::new();
    let edits = PresetEdits::new(dir.path());
    edits.save(Preset::HipHop, &studio_kit()).unwrap();
    assert!(dir.path().join("hipHop").exists());
    let mut kit = edits.load(Preset::HipHop).unwrap();
    for instrument in Instrument::ALL {
        kit.set(instrument, Layer::Normal, None).unwrap();
    }
    edits.save(Preset::HipHop, &kit).unwrap();
    assert_eq!(edits.edited(), []);
    assert!(!dir.path().join("hipHop").exists());
    edits.save(Preset::HipHop, &kit).unwrap();
}

#[test]
fn restoring_brings_every_preset_back() {
    let dir = TempDir::new();
    let edits = PresetEdits::new(dir.path());
    edits.restore().unwrap();
    edits.save(Preset::Rock, &studio_kit()).unwrap();
    edits.save(Preset::Metal, &studio_kit()).unwrap();
    assert_eq!(edits.edited(), [Preset::Rock, Preset::Metal]);
    edits.restore().unwrap();
    assert_eq!(edits.edited(), []);
    assert_eq!(
        edits.load(Preset::Rock).unwrap(),
        UserKit::new(Preset::Rock)
    );
}
