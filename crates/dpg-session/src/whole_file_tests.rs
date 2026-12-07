use super::*;
use crate::test_util::TempDir;

#[test]
fn a_file_is_written_whole_over_the_old_one() {
    let dir = TempDir::new();
    let path = dir.path().join("data").join("state.json");
    write_whole(&path, "first").unwrap();
    write_whole(&path, "second").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "second");
    assert!(
        !path.with_extension("new").exists(),
        "nothing left beside it"
    );
}
