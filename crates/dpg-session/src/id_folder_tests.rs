use super::*;
use crate::test_util::TempDir;

#[test]
fn ids_are_the_names_with_the_suffix_and_nothing_else() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path()).unwrap();
    for name in ["1.json", "3.json", "2.new", "x.json", "4"] {
        fs::write(dir.path().join(name), "").unwrap();
    }
    let mut found = ids(dir.path(), ".json");
    found.sort();
    assert_eq!(found, [1, 3]);
    assert_eq!(ids(dir.path(), ""), [4]);
    assert!(ids(&dir.path().join("missing"), "").is_empty());
}

#[test]
fn the_next_id_follows_the_highest() {
    assert_eq!(next_id(&[]), 1);
    assert_eq!(next_id(&[1, 5, 2]), 6);
}
