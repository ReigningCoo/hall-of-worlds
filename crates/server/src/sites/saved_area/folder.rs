//! Where Saved Areas' files are, and reading, listing and writing them.

use std::path::{Path, PathBuf};

use shared::saved_area::SavedArea;

/// The folder to use instead of the repo's `dev_areas/`.
pub(crate) const AREAS_VARIABLE: &str = "HOW_DEBUG_AREAS";

/// The folder Saved Areas are kept in: `HOW_DEBUG_AREAS`, else the
/// checkout's own `dev_areas/` (worked out when the server was built, so
/// `play.cmd`'s copies and worktrees all find their checkout's).
pub(crate) fn folder() -> PathBuf {
    match std::env::var_os(AREAS_VARIABLE) {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dev_areas"),
    }
}

/// The file of the Saved Area `name` in `folder`.
fn file_of(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!("{name}.ron"))
}

/// Reads the Saved Area `name` from `folder`, unchecked, its name set from
/// the file's. An error for a bad name, a missing file or one that doesn't
/// read.
pub(crate) fn read(folder: &Path, name: &str) -> Result<SavedArea, String> {
    if !SavedArea::is_good_name(name) {
        return Err(format!(
            "{name:?} can't name a Saved Area: letters, digits, - and _ only"
        ));
    }
    let path = file_of(folder, name);
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("can't read {}: {error}", path.display()))?;
    let mut area = SavedArea::from_ron(&text).map_err(|error| format!("{name}.ron: {error}"))?;
    area.name = name.to_owned();
    Ok(area)
}

/// Every Saved Area in `folder` by name, each with what is wrong with it
/// (empty when it loads).
pub(crate) fn list(folder: &Path) -> Vec<(String, Vec<String>)> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "ron").then_some(())?;
            Some(path.file_stem()?.to_str()?.to_owned())
        })
        .filter(|name| SavedArea::is_good_name(name))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let faults = match read(folder, &name) {
                Ok(area) => area.check().iter().map(ToString::to_string).collect(),
                Err(error) => vec![error],
            };
            (name, faults)
        })
        .collect()
}

/// Writes `area` into `folder` as its name's file (made if missing), only
/// over an existing one with `overwrite`. Its path, or why not.
pub(crate) fn write(folder: &Path, area: &SavedArea, overwrite: bool) -> Result<PathBuf, String> {
    if !SavedArea::is_good_name(&area.name) {
        let name = &area.name;
        return Err(format!(
            "{name:?} can't name a Saved Area: letters, digits, - and _ only"
        ));
    }
    let path = file_of(folder, &area.name);
    if path.exists() && !overwrite {
        let name = &area.name;
        return Err(format!(
            "{name} is saved already: save over it with overwrite"
        ));
    }
    let text = area.to_ron();
    std::fs::create_dir_all(folder)
        .map_err(|error| format!("can't make {}: {error}", folder.display()))?;
    // Through a new file and a rename, so a failure leaves the old one whole.
    let new = path.with_extension("ron.new");
    std::fs::write(&new, text)
        .map_err(|error| format!("can't write {}: {error}", new.display()))?;
    std::fs::rename(&new, &path)
        .map_err(|error| format!("can't write {}: {error}", path.display()))?;
    Ok(path)
}
