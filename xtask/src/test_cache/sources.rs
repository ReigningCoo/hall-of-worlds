//! Hashing the files a program is built from: Rust sources by their tokens,
//! anything else byte for byte. Each file is only worked out once, however
//! many programs use it.

use super::readers::{depends_on_text, shares_anything};
use super::snapshot::{Snapshot, hash_of};
use super::{parallel, tokens};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use web_delta::{hex, sha256};

/// One file as it is now.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Source {
    /// The hash of its bytes.
    pub(crate) raw: String,
    /// The hash of its tokens; of its bytes, if it isn't Rust.
    pub(crate) tokens: String,
    /// Why its result could depend on more than its tokens, if it could.
    pub(crate) reads: Option<String>,
    /// Whether other files could use what is in it.
    pub(crate) shared: bool,
}

#[derive(Default)]
pub(crate) struct Sources(HashMap<PathBuf, Option<Source>>);

impl Sources {
    /// Reads those of `files` not read yet.
    pub(crate) fn read(&mut self, root: &Path, files: &[PathBuf]) {
        let new: Vec<&PathBuf> = files
            .iter()
            .filter(|file| !self.0.contains_key(*file))
            .collect();
        let read = parallel::map(&new, |file| read(&root.join(file)));
        self.0.extend(new.into_iter().cloned().zip(read));
    }

    /// A file that was read, if it is as it was before the tests were built.
    pub(crate) fn unchanged(&self, file: &Path, before: &Snapshot) -> Result<&Source, String> {
        let source = self.0.get(file).and_then(Option::as_ref);
        let source = source.ok_or_else(|| format!("{} can't be read", file.display()))?;
        match before.hash(file) {
            Some(raw) if raw == source.raw => Ok(source),
            Some(_) => Err(format!("{} changed during the build", file.display())),
            None => Err(format!("{} isn't where sources are", file.display())),
        }
    }
}

fn read(file: &Path) -> Option<Source> {
    if file.extension().is_none_or(|kind| kind != "rs") {
        let raw = hash_of(file)?;
        return Some(Source {
            tokens: raw.clone(),
            raw,
            reads: None,
            shared: false,
        });
    }
    let bytes = fs::read(file).ok()?;
    let found = tokens::of(std::str::from_utf8(&bytes).ok()?)?;
    Some(Source {
        raw: hex(&sha256(&bytes)),
        tokens: hex(&sha256(&tokens::bytes(&found))),
        reads: depends_on_text(&found),
        shared: shares_anything(&found),
    })
}
