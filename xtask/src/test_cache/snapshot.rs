//! The project's files as they were just before the tests were built, to know
//! that what is read afterwards is what the compiler read.

use super::parallel;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use web_delta::{hex, sha256};

/// Where every file the crates are built from is. One from elsewhere isn't
/// in the snapshot, so whatever uses it has no token key.
const FOLDERS: &[&str] = &["crates", "docs"];

/// Each file's hash, by its path from the workspace root.
pub(crate) struct Snapshot(HashMap<PathBuf, String>);

impl Snapshot {
    pub(crate) fn take(root: &Path) -> Self {
        let mut files = Vec::new();
        for folder in FOLDERS {
            list(&root.join(folder), &mut files);
        }
        let hashes = parallel::map(&files, |file| hash_of(file));
        let paths = files.iter().map(|file| file.strip_prefix(root));
        let known = paths.zip(hashes).filter_map(|(path, hash)| {
            // One that can't be read is as good as not there.
            Some((path.ok()?.to_path_buf(), hash?))
        });
        Self(known.collect())
    }

    /// The hash of the file at `path` (from the root), if it was there.
    pub(crate) fn hash(&self, path: &Path) -> Option<&str> {
        self.0.get(path).map(String::as_str)
    }
}

/// The hash of a file's bytes as they are now.
pub(crate) fn hash_of(file: &Path) -> Option<String> {
    Some(hex(&sha256(&fs::read(file).ok()?)))
}

/// Every file in a folder and the folders inside it.
fn list(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            list(&path, files);
        } else {
            files.push(path);
        }
    }
}
