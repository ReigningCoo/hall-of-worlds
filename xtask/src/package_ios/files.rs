//! Running the Mac's tools and moving files about, for `package-ios`.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Zips a file or folder as Finder would, keeping the folder itself.
pub(crate) fn zip(from: &Path, to: &Path) -> Result<(), String> {
    let mut ditto = Command::new("ditto");
    ditto
        .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
        .arg(from)
        .arg(to);
    let folder = from.parent().unwrap_or(from);
    run_in(&mut ditto, folder, "ditto")
}

/// Runs a program in a folder, an error naming it if it fails.
pub(crate) fn run_in(command: &mut Command, folder: &Path, name: &str) -> Result<(), String> {
    command.current_dir(folder);
    run(command, name)
}

/// Runs a program, an error naming it if it fails.
pub(crate) fn run(command: &mut Command, name: &str) -> Result<(), String> {
    let ran = command.status().is_ok_and(|status| status.success());
    if ran {
        Ok(())
    } else {
        Err(format!("{name} failed"))
    }
}

/// Runs a program and returns what it printed, an error naming it if it
/// fails.
pub(crate) fn output(command: &mut Command, name: &str) -> Result<String, String> {
    let out = command
        .output()
        .map_err(|error| format!("can't start {name}: {error}"))?;
    if !out.status.success() {
        return Err(format!(
            "{name} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Copies a file, making its folder.
pub(crate) fn copy(from: &Path, to: &Path) -> Result<(), String> {
    to.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::copy(from, to).map(|_| ()))
        .map_err(|error| format!("can't copy {} to {}: {error}", from.display(), to.display()))
}

/// Writes a file, making its folder.
pub(crate) fn write(to: &Path, bytes: &[u8]) -> Result<(), String> {
    to.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(to, bytes))
        .map_err(|error| format!("can't write {}: {error}", to.display()))
}

/// Copies the app's icon as a PNG without an alpha channel: App Store
/// Connect refuses an icon that has one, even when every pixel is opaque.
pub(super) fn icon(from: &Path, to: &Path) -> Result<(), String> {
    let picture = image::open(from)
        .map_err(|error| format!("can't read {}: {error}", from.display()))?
        .to_rgb8();
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    picture
        .save(to)
        .map_err(|error| format!("can't write {}: {error}", to.display()))
}
