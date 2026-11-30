//! Each named ranged weapon's picture for the wiki (`cargo xtask wiki --pictures`):
//! the one its page's facts were found from.

use std::fs;
use std::path::{Path, PathBuf};

use shared::ranged::designs;

/// Where ranged weapons' pictures go, from the workspace root.
pub(super) const RANGED_PICTURES: &str = "docs/assets/ranged-weapons";
/// Pixels per cell of a weapon's longest side, as the blades'.
const PIXELS_PER_CELL: u32 = 128;

/// Each named ranged weapon's picture to save: where, its pixels along its
/// longest side and the weapon pictured, as JSON. Removes pictures no weapon
/// has any more.
pub(super) fn ranged_pictures(root: &Path) -> Result<Vec<(PathBuf, u32, String)>, String> {
    let folder = root.join(RANGED_PICTURES);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("Can't make {}: {error}", folder.display()))?;
    let mut pictures = Vec::new();
    for design in designs().filter(|design| !design.is_generic()) {
        let item = super::ranged_facts::facts(design).example;
        let shape = item.shape();
        let pixels = PIXELS_PER_CELL * u32::from(shape.width.max(shape.height));
        let json = serde_json::to_string(&item).map_err(|error| error.to_string())?;
        let file = super::weapon_page::file_name(design.name());
        pictures.push((folder.join(format!("{file}.png")), pixels, json));
    }
    for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
        if !pictures.iter().any(|(path, ..)| *path == entry.path()) {
            let _ = fs::remove_file(entry.path());
            println!(
                "==> Removed {RANGED_PICTURES}/{}",
                entry.file_name().to_string_lossy()
            );
        }
    }
    Ok(pictures)
}
