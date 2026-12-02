//! Each named blunt weapon's picture for the wiki (`cargo xtask wiki
//! --pictures`): the one its page's facts were found from, as others see it.

use std::fs;
use std::path::{Path, PathBuf};

use shared::blunt::named_weapons;

use super::blunt_family::FAMILIES;

/// Where blunt weapons' pictures go, from the workspace root.
pub(super) const BLUNT_PICTURES: &str = "docs/assets/blunt-weapons";
/// Pixels per cell of a weapon's longest side, as the blades'.
const PIXELS_PER_CELL: u32 = 128;

/// Each named blunt weapon's picture to save: where, its pixels along its
/// longest side and the weapon pictured, as JSON. Removes pictures no weapon
/// has any more.
pub(super) fn blunt_pictures(root: &Path) -> Result<Vec<(PathBuf, u32, String)>, String> {
    let folder = root.join(BLUNT_PICTURES);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("Can't make {}: {error}", folder.display()))?;
    let mut pictures = Vec::new();
    for family in &FAMILIES {
        for name in named_weapons(family.family) {
            let item = super::blunt_facts::facts(name).example;
            let shape = item.shape();
            let pixels = PIXELS_PER_CELL * u32::from(shape.width.max(shape.height));
            let json = serde_json::to_string(&item).map_err(|error| error.to_string())?;
            let file = super::blunt_words::file_name(name);
            pictures.push((folder.join(format!("{file}.png")), pixels, json));
        }
    }
    for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
        if !pictures.iter().any(|(path, ..)| *path == entry.path()) {
            let _ = fs::remove_file(entry.path());
            println!(
                "==> Removed {BLUNT_PICTURES}/{}",
                entry.file_name().to_string_lossy()
            );
        }
    }
    Ok(pictures)
}
