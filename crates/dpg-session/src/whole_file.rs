//! Writing a file whole, so a crash mid-write leaves the old one: the
//! saved grooves, the state file and a renamed kit's `kit.json`.

use std::fs;
use std::io;
use std::path::Path;

#[cfg(test)]
#[path = "whole_file_tests.rs"]
mod tests;

/// Writes `contents` to `path` whole: to a `.new` file beside it first,
/// then moved over it. Makes the folder if it isn't there.
pub fn write_whole(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let new = path.with_extension("new");
    fs::write(&new, contents)?;
    fs::rename(&new, path)
}
