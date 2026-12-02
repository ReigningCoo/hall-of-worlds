//! Each shield design's picture for the wiki (`cargo xtask wiki --pictures`):
//! the one its page's facts were found from.

use std::fs;
use std::path::{Path, PathBuf};

use super::shield_family::{FAMILIES, made};

/// Where shields' pictures go, from the workspace root.
pub(super) const SHIELD_PICTURES: &str = "docs/assets/shields";
/// Pixels per cell of a shield's longest side, as weapons'.
const PIXELS_PER_CELL: u32 = 128;

/// Each design's picture to save: where, its pixels along its longest side
/// and the shield pictured, as JSON. Removes pictures no design has any more.
pub(super) fn shield_pictures(root: &Path) -> Result<Vec<(PathBuf, u32, String)>, String> {
    let folder = root.join(SHIELD_PICTURES);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("Can't make {}: {error}", folder.display()))?;
    let mut pictures = Vec::new();
    for family in &FAMILIES {
        for design in made(family.family) {
            let item = super::shield_facts::facts(design).example;
            let shape = item.shape();
            let pixels = PIXELS_PER_CELL * u32::from(shape.width.max(shape.height));
            let json = serde_json::to_string(&item).map_err(|error| error.to_string())?;
            let file = super::blunt_words::file_name(design.name());
            pictures.push((folder.join(format!("{file}.png")), pixels, json));
        }
    }
    for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
        if !pictures.iter().any(|(path, ..)| *path == entry.path()) {
            let _ = fs::remove_file(entry.path());
            println!(
                "==> Removed {SHIELD_PICTURES}/{}",
                entry.file_name().to_string_lossy()
            );
        }
    }
    Ok(pictures)
}
