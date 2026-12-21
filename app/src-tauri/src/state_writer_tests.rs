use super::*;

/// A folder of its own under the system's temp folder, empty.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dpg-app-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_failed_write_is_tried_again() {
    let dir = folder("retry");
    // A file where the data folder should be: the write can't make it.
    let blocker = dir.join("data");
    std::fs::write(&blocker, "").unwrap();
    let path = blocker.join("state.json");
    let mut written = String::new();

    assert!(!write_new(&path, "{}".to_string(), &mut written));
    assert_eq!(written, "", "a failed write isn't taken as written");

    std::fs::remove_file(&blocker).unwrap();
    assert!(write_new(&path, "{}".to_string(), &mut written));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_same_state_is_written_once() {
    let dir = folder("once");
    let path = dir.join("state.json");
    let mut written = String::new();

    assert!(write_new(&path, "{}".to_string(), &mut written));
    std::fs::remove_file(&path).unwrap();
    assert!(write_new(&path, "{}".to_string(), &mut written));
    assert!(!path.exists(), "nothing new, nothing written");
    let _ = std::fs::remove_dir_all(&dir);
}
