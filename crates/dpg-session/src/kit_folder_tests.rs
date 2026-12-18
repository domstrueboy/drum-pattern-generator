use dpg_samples::Preset;
use drum_patterns::Instrument;

use super::*;
use crate::kit_files::MANIFEST;
use crate::test_util::{TempDir, studio_kit as kit};
use crate::user_kit::Layer;

#[test]
fn a_saved_kit_loads_as_it_was() {
    let dir = TempDir::new();
    let folder = KitFolder::new(dir.path());
    assert_eq!(folder.list(), [], "no folder yet, no kits");
    let id = folder.save(None, &kit()).unwrap();
    assert_eq!(folder.load(id).unwrap(), kit());
    assert_eq!(
        folder.list(),
        [KitEntry {
            id,
            name: "Studio".into()
        }]
    );
    let folder = dir.path().join(id.to_string());
    assert!(
        folder.join("snare-ghost.wav").exists(),
        "named by its place"
    );
    assert!(
        folder.join("kick-normal").exists(),
        "no extension, none added"
    );
}

#[test]
fn saving_again_replaces_the_kit() {
    let dir = TempDir::new();
    let folder = KitFolder::new(dir.path());
    let id = folder.save(None, &kit()).unwrap();
    let mut changed = kit();
    changed.name = "Live".into();
    changed.fill = Preset::Jazz;
    changed.set(Instrument::Snare, Layer::Normal, None).unwrap();
    assert_eq!(folder.save(Some(id), &changed).unwrap(), id);
    assert_eq!(folder.load(id).unwrap(), changed);
    assert!(
        !dir.path()
            .join(id.to_string())
            .join("snare-ghost.wav")
            .exists()
    );
    assert_eq!(folder.list().len(), 1);
}

#[test]
fn new_kits_take_the_next_id_and_list_oldest_first() {
    let dir = TempDir::new();
    let folder = KitFolder::new(dir.path());
    let mut b = kit();
    b.name = "B".into();
    let first = folder.save(None, &kit()).unwrap();
    let second = folder.save(None, &b).unwrap();
    assert!(second > first);
    let names: Vec<String> = folder.list().into_iter().map(|k| k.name).collect();
    assert_eq!(names, ["Studio", "B"]);
    folder.delete(first).unwrap();
    assert_eq!(folder.list().len(), 1);
    assert!(folder.load(first).is_err());
}

#[test]
fn a_damaged_kit_is_left_out_of_the_list() {
    let dir = TempDir::new();
    let folder = KitFolder::new(dir.path());
    let id = folder.save(None, &kit()).unwrap();
    let broken = dir.path().join("99");
    std::fs::create_dir_all(&broken).unwrap();
    std::fs::write(broken.join(MANIFEST), "{").unwrap();
    std::fs::create_dir_all(dir.path().join("7.new")).unwrap();
    assert_eq!(folder.list().iter().map(|k| k.id).collect::<Vec<_>>(), [id]);
}

#[test]
fn renaming_keeps_the_files_and_a_missing_kit_is_an_error() {
    let dir = TempDir::new();
    let folder = KitFolder::new(dir.path());
    let id = folder.save(None, &kit()).unwrap();
    folder.rename(id, "Room").unwrap();
    let mut renamed = kit();
    renamed.name = "Room".into();
    assert_eq!(folder.load(id).unwrap(), renamed);
    assert!(folder.rename(id + 1, "Gone").is_err());
    assert!(!dir.path().join((id + 1).to_string()).exists());
}
