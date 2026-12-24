//! Which sources each built file was really compiled from. Cargo goes by when
//! files were changed, so a source put back with an old date, or another
//! worktree sharing the target folder, can leave it taking an old program as
//! up to date. The program's own key can't be fooled by that, but a key made
//! from the sources could be. So the sources are noted when a file is
//! compiled, and must still be the same whenever it is used again.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The file's name in cargo's target folder.
const FILE: &str = "xtask-compiled-sources.txt";

/// When a file was written and how long it is: a file built again differs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stamp {
    written: SystemTime,
    length: u64,
}

impl Stamp {
    pub(crate) fn of(file: &Path) -> Option<Self> {
        let about = fs::metadata(file).ok()?;
        Some(Self {
            written: about.modified().ok()?,
            length: about.len(),
        })
    }

    pub(crate) fn is_by(&self, time: SystemTime) -> bool {
        self.written <= time
    }

    fn text(&self) -> Option<String> {
        let written = self.written.duration_since(UNIX_EPOCH).ok()?;
        Some(format!("{} {}", written.as_nanos(), self.length))
    }
}

/// The notes, by built file: its stamp and the hash of its sources.
pub(crate) struct Compiled {
    notes: HashMap<String, (String, String)>,
    file: PathBuf,
}

impl Compiled {
    pub(crate) fn load(target: &Path) -> Self {
        let file = target.join(FILE);
        let text = fs::read_to_string(&file).unwrap_or_default();
        let note = |line: &str| {
            let mut parts = line.split('\t').map(str::to_owned);
            Some((parts.next()?, (parts.next()?, parts.next()?)))
        };
        Self {
            notes: text.lines().filter_map(note).collect(),
            file,
        }
    }

    /// Notes that `built` was just compiled from these sources.
    pub(crate) fn note(&mut self, built: &Path, stamp: Stamp, sources: &str) {
        let name = built.to_string_lossy().into_owned();
        if let Some(stamp) = stamp.text() {
            self.notes.insert(name, (stamp, sources.to_owned()));
        } else {
            self.notes.remove(&name);
        }
    }

    /// Whether `built` is known to be compiled from these sources.
    pub(crate) fn is_from(&self, built: &Path, stamp: Stamp, sources: &str) -> bool {
        let note = self.notes.get(built.to_string_lossy().as_ref());
        note.is_some_and(|(noted, from)| Some(noted) == stamp.text().as_ref() && from == sources)
    }

    /// Writes the notes down, but for files since deleted. Failing only means
    /// tests run that needn't have.
    pub(crate) fn save(&self) {
        let mut lines: Vec<String> = self
            .notes
            .iter()
            .filter(|(built, _)| Path::new(built).exists())
            .map(|(built, (stamp, sources))| format!("{built}\t{stamp}\t{sources}\n"))
            .collect();
        lines.sort();
        if let Err(error) = fs::write(&self.file, lines.concat()) {
            eprintln!("warning: couldn't write {}: {error}", self.file.display());
        }
    }
}

#[cfg(test)]
mod tests;
