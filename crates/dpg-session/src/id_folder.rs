//! What the kit and groove folders share: entries named by id, and the
//! next id to save under.

use std::fs;
use std::io;
use std::path::Path;

#[cfg(test)]
#[path = "id_folder_tests.rs"]
mod tests;

/// The ids of the entries in `dir` named `{id}{suffix}`; other entries
/// are ignored, and a missing folder holds none.
pub(crate) fn ids(dir: &Path, suffix: &str) -> Vec<u32> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| {
            e.ok()?
                .file_name()
                .to_str()?
                .strip_suffix(suffix)?
                .parse()
                .ok()
        })
        .collect()
}

/// One past the highest id, so a deleted one is never reused while a
/// later one exists; 1 in an empty folder.
pub(crate) fn next_id(ids: &[u32]) -> u32 {
    ids.iter().max().map_or(1, |m| m + 1)
}

/// A file that's there but doesn't read as what it should be.
pub(crate) fn invalid(why: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.to_string())
}
