use super::*;

fn url(text: &str) -> FilePath {
    FilePath::Url(tauri::Url::parse(text).unwrap())
}

#[test]
fn a_path_shows_its_file_name() {
    let path = FilePath::Path(std::path::PathBuf::from("/music/kit/Snare 1.wav"));
    assert_eq!(file_name(&path), "Snare 1.wav");
}

#[test]
fn a_content_link_shows_the_name_it_carries() {
    let link = url(
        "content://com.android.externalstorage.documents/document/primary%3AMusic%2FKit%2FSnare%201.wav",
    );
    assert_eq!(file_name(&link), "Snare 1.wav");
    let id = url("content://com.android.providers.media.documents/document/audio%3A1234");
    assert_eq!(file_name(&id), "1234", "no name in it, so its id");
}

#[test]
fn percent_signs_that_arent_codes_stay() {
    assert_eq!(percent_decode("100%25 %zz %"), "100% %zz %");
    assert_eq!(percent_decode("%D0%B1%D0%BE%D1%87%D0%BA%D0%B0"), "бочка");
}

#[test]
fn the_state_is_written_whole_over_the_old_one() {
    let dir = std::env::temp_dir().join(format!("dpg-app-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("data").join("state.json");
    write_whole(&path, "first").unwrap();
    write_whole(&path, "second").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "second");
    assert!(
        !path.with_extension("new").exists(),
        "nothing left beside it"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
