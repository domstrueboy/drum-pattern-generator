use super::*;
use crate::test_util::{TempDir, wav};

fn sample(name: &str, hz: f32) -> Option<Sample> {
    Some(Sample::new(name, wav(hz)))
}

/// Electro throughout, a snare of its own with a ghost, and a kick.
fn kit() -> UserKit {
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

#[test]
fn an_instrument_without_a_file_plays_the_preset() {
    let built = kit().build(48_000).unwrap();
    assert_eq!(built.rate(), 48_000);
    for instrument in [Instrument::HiHat, Instrument::Crash] {
        assert_eq!(
            built.sound(instrument),
            Some(&preset_sound(Preset::Electro, instrument, 48_000)),
            "{instrument:?}"
        );
    }
    let snare = built.sound(Instrument::Snare).unwrap();
    assert_ne!(
        snare,
        &preset_sound(Preset::Electro, Instrument::Snare, 48_000)
    );
    let (normal, _) = snare.hit(drum_patterns::HitKind::Normal);
    let (ghost, _) = snare.hit(drum_patterns::HitKind::Ghost);
    assert_ne!(normal, ghost, "the ghost sample plays for ghost notes");
}

#[test]
fn a_ghost_needs_a_normal_sample_and_goes_with_it() {
    let mut kit = kit();
    assert_eq!(
        kit.set(Instrument::HiHat, Layer::Ghost, sample("g.wav", 300.0)),
        Err(NeedsNormal)
    );
    kit.set(Instrument::Snare, Layer::Normal, None).unwrap();
    assert_eq!(kit.samples(Instrument::Snare), &Samples::default());
}

#[test]
fn a_file_that_isnt_audio_names_its_instrument() {
    let mut kit = UserKit::new(Preset::Rock);
    kit.set(
        Instrument::Crash,
        Layer::Normal,
        Some(Sample::new("notes.txt", b"not audio".to_vec())),
    )
    .unwrap();
    let (instrument, _) = kit.build(48_000).unwrap_err();
    assert_eq!(instrument, Instrument::Crash);
}

#[test]
fn a_saved_kit_loads_as_it_was() {
    let dir = TempDir::new();
    let library = Library::new(dir.path());
    assert_eq!(library.list(), [], "no folder yet, no kits");
    let id = library.save(None, &kit()).unwrap();
    assert_eq!(library.load(id).unwrap(), kit());
    assert_eq!(
        library.list(),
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
    let library = Library::new(dir.path());
    let id = library.save(None, &kit()).unwrap();
    let mut changed = kit();
    changed.name = "Live".into();
    changed.fill = Preset::Jazz;
    changed.set(Instrument::Snare, Layer::Normal, None).unwrap();
    assert_eq!(library.save(Some(id), &changed).unwrap(), id);
    assert_eq!(library.load(id).unwrap(), changed);
    assert!(
        !dir.path()
            .join(id.to_string())
            .join("snare-ghost.wav")
            .exists()
    );
    assert_eq!(library.list().len(), 1);
}

#[test]
fn new_kits_take_the_next_id_and_list_oldest_first() {
    let dir = TempDir::new();
    let library = Library::new(dir.path());
    let mut b = kit();
    b.name = "B".into();
    let first = library.save(None, &kit()).unwrap();
    let second = library.save(None, &b).unwrap();
    assert!(second > first);
    let names: Vec<String> = library.list().into_iter().map(|k| k.name).collect();
    assert_eq!(names, ["Studio", "B"]);
    library.delete(first).unwrap();
    assert_eq!(library.list().len(), 1);
    assert!(library.load(first).is_err());
}

#[test]
fn a_damaged_kit_is_left_out_of_the_list() {
    let dir = TempDir::new();
    let library = Library::new(dir.path());
    let id = library.save(None, &kit()).unwrap();
    let broken = dir.path().join("99");
    std::fs::create_dir_all(&broken).unwrap();
    std::fs::write(broken.join(MANIFEST), "{").unwrap();
    std::fs::create_dir_all(dir.path().join("7.new")).unwrap();
    assert_eq!(
        library.list().iter().map(|k| k.id).collect::<Vec<_>>(),
        [id]
    );
}
