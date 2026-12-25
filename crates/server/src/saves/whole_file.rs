//! Writing a file so that it is always whole, whenever the program or the
//! computer stops.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Writes `text` to `file`: to a new file beside it (ending in `.new`), told
/// to be really on the disk, which then takes its place. Without that, some
/// file systems move the new name into place before its contents are written,
/// so a power cut could leave an empty file.
pub(crate) fn write_whole(file: &Path, text: &str) -> io::Result<()> {
    write_whole_with(file, text, OpenOptions::new())
}

/// The same, opening the new file with these options (such as who may read it).
pub(crate) fn write_whole_with(
    file: &Path,
    text: &str,
    mut options: OpenOptions,
) -> io::Result<()> {
    let mut name = file.file_name().unwrap_or_default().to_owned();
    name.push(".new");
    let new = file.with_file_name(name);
    let mut open = options.write(true).create(true).truncate(true).open(&new)?;
    open.write_all(text.as_bytes())?;
    open.sync_all()?;
    drop(open);
    fs::rename(&new, file)
}
