//! The spells mobs may know on this server (`shared::grimoire`, mob combat
//! abilities plan PR 4): the game's own, with its mods' replacing a spell by
//! `key` or adding more. Mods are the `grimoire/*.ron` files in the mods
//! folder (`crate::mods`), each a list of grimoire spells, read in name order
//! at start. Never sent to clients. Shared with every world
//! (`ServerWorlds::use_grimoire`) for mobs' casting (`connections::cast`).

use std::path::Path;
use std::sync::Arc;

use bevy::log::{info, warn};
use shared::grimoire::Grimoire;

/// The grimoire for a server keeping its data in `data` (none: the game's own).
pub(crate) fn load(data: Option<&Path>) -> Arc<Grimoire> {
    let grimoire = match crate::mods::folder(data) {
        Some(folder) => with_mods(&folder.join("grimoire")),
        None => Grimoire::built_in(),
    };
    Arc::new(grimoire)
}

/// The game's grimoire with the spells in every `.ron` file in `folder`, in
/// name order. A file that can't be read or has a wrong spell is warned
/// about and left out.
fn with_mods(folder: &Path) -> Grimoire {
    let mut grimoire = Grimoire::built_in();
    for (file, text) in crate::mods::ron_files(folder) {
        match text.and_then(|text| Grimoire::read(&text)) {
            Ok(spells) => {
                let count = spells.len();
                let replaced = grimoire.merge(spells);
                info!(
                    "Grimoire from {}: {count} spells, {replaced} replacing the game's",
                    file.display()
                );
            }
            Err(error) => warn!("Leaving out the grimoire in {}: {error}", file.display()),
        }
    }
    grimoire
}

#[cfg(test)]
mod tests;
