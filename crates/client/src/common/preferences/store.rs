//! Where `Preferences` are kept natively: a file that is always whole, however
//! the game stops, and a copy of one that couldn't be read.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use bevy::prelude::*;

/// `HOW_PREFERENCES`, or `Hall of Worlds/client/client.ron` in the user's data
/// folder (the app's own on Android: `server::user_data_folder`).
pub(in crate::common) fn path() -> Option<PathBuf> {
    env::var_os("HOW_PREFERENCES").map(Into::into).or_else(|| {
        server::user_data_folder().map(|folder| {
            folder
                .join("Hall of Worlds")
                .join("client")
                .join("client.ron")
        })
    })
}

pub(super) fn load() -> Option<String> {
    let path = path()?;
    match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            warn!("Can't read {}: {error}", path.display());
            set_aside();
            None
        }
    }
}

/// Copies the file, which couldn't be read, beside itself: the next change
/// saves over it.
pub(super) fn set_aside() {
    let Some(path) = path() else {
        return;
    };
    match copy_aside(&path) {
        Ok(kept) => warn!("Kept the unreadable preferences as {}", kept.display()),
        Err(error) => warn!("Can't keep a copy of {}: {error}", path.display()),
    }
}

/// Copies `client.ron` to `client.unreadable.ron`, in place of any before.
fn copy_aside(path: &Path) -> io::Result<PathBuf> {
    let kept = path.with_extension("unreadable.ron");
    fs::copy(path, &kept)?;
    Ok(kept)
}

pub(super) fn save(text: &str) {
    let Some(path) = path() else {
        return;
    };
    if let Err(error) = write_through_new(&path, text) {
        warn!("Can't save preferences in {}: {error}", path.display());
    }
}

/// Writes all of a file or none of it: to a new one, which takes its place.
/// (Not waiting for the disk, as a slider being dragged saves every frame.)
fn write_through_new(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("ron.new");
    fs::write(&new, text)?;
    fs::rename(new, path)
}

#[cfg(test)]
mod tests;
