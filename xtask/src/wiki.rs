//! `cargo xtask wiki [--pictures]`: the players' wiki pages made from the
//! game's data, so they say what the game does: a page per built-in herb
//! (`docs/herbs/`) and the Herbs page's "Where they grow" table, from
//! `shared::herb`; a page per fruit and nut (`docs/fruit/`) and the Fruit and
//! nuts page's tables, from `shared::fruit`; a page per vegetable, pulse and
//! grain (`docs/vegetables/`), grains' with a Flour section (`shared::flour`),
//! and that page's table, from `shared::vegetable`; a page per mushroom,
//! fungus and lichen (`docs/fungi/`) and that page's table, from
//! `shared::fungus`; the Logs and kindling
//! page's table of woods (`shared::tree`, `shared::woodcutting`);
//! and the Weapons page, a page per
//! family and a page per named weapon (`docs/weapons/`), from `shared::blade`;
//! the Blunt weapons page, a page per family and per named blunt weapon
//! (`docs/blunt-weapons/`), from `shared::blunt`;
//! the Ranged weapons page, a page per family and per named ranged weapon
//! (`docs/ranged-weapons/`), from `shared::ranged`; and a page per shield
//! family and design under the Shields page (`docs/shields/`), from
//! `shared::shield`. A test fails if the pages
//! checked in differ from what this writes. With `--pictures` it also starts a
//! development copy of the game and saves each herb's, fruit's, vegetable's,
//! flour's, fungus's, log's, named weapon's, named blunt weapon's, named
//! ranged weapon's and shield design's picture into `docs/assets/herbs/`,
//! `docs/assets/fruit/`, `docs/assets/vegetables/`, `docs/assets/flour/`,
//! `docs/assets/fungi/`,
//! `docs/assets/logs/` and
//! `docs/assets/weapons/`, `docs/assets/blunt-weapons/`,
//! `docs/assets/ranged-weapons/` and `docs/assets/shields/`.

mod blunt_facts;
mod blunt_family;
mod blunt_lines;
mod blunt_overview;
mod blunt_page;
mod blunt_pictures;
#[cfg(test)]
mod blunt_tests;
mod blunt_words;
mod flour_pictures;
mod fruit_facts;
mod fruit_page;
mod fruit_table;
mod fungus_facts;
mod fungus_page;
mod fungus_pictures;
mod fungus_table;
mod glass_pottery_pictures;
mod herb_page;
mod herb_table;
mod log_pictures;
mod pictures;
mod ranged_facts;
mod ranged_family;
mod ranged_lines;
mod ranged_page;
mod ranged_pictures;
mod shield_facts;
mod shield_family;
mod shield_lines;
mod shield_page;
mod shield_pictures;
#[cfg(test)]
mod shield_tests;
mod shield_words;
#[cfg(test)]
mod tests;
mod vegetable_facts;
mod vegetable_page;
mod vegetable_table;
mod weapon_facts;
mod weapon_family;
mod weapon_lines;
mod weapon_page;
mod wood_table;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use shared::fruit::Fruits;
use shared::fungus::Fungi;
use shared::herb::Herbs;
use shared::vegetable::Vegetables;

pub const USAGE: &str = "\
  wiki [--pictures]
            Write the wiki pages made from the game's data: a page per herb
            in docs/herbs/ and the Herbs page's table, a page per fruit and nut
            in docs/fruit/ and that page's tables, a page per vegetable,
            pulse and grain in docs/vegetables/ and that page's table, a
            page per mushroom, fungus and lichen in docs/fungi/ and that
            page's table, the Logs and kindling page's table of woods, and the
            weapons' pages in docs/weapons/, docs/blunt-weapons/ and
            docs/ranged-weapons/, and the shields' in docs/shields/.
            --pictures also builds and starts the game (debug API on, scratch
            data, title \"Dev:\") and saves each herb's, fruit's,
            vegetable's, flour's, fungus's, log's, named (ranged) weapon's
            and shield's picture into docs/assets/herbs/, docs/assets/fruit/,
            docs/assets/vegetables/, docs/assets/flour/, docs/assets/fungi/,
            docs/assets/logs/, docs/assets/weapons/,
            docs/assets/blunt-weapons/, docs/assets/ranged-weapons/ and
            docs/assets/shields/.";

/// Where the herbs' pages are, from the workspace root.
const HERB_FOLDER: &str = "docs/herbs";
/// The Herbs page, whose table is written between `herb_table::START` and `END`.
const HERB_INDEX: &str = "docs/herbs/index.md";
/// Where the fruits' and nuts' pages are, from the workspace root.
const FRUIT_FOLDER: &str = "docs/fruit";
/// The Fruit and nuts page, whose tables are written between `fruit_table`'s
/// comments.
const FRUIT_INDEX: &str = "docs/fruit/index.md";
/// Where the vegetables', pulses' and grains' pages are, from the workspace root.
const VEGETABLE_FOLDER: &str = "docs/vegetables";
/// The Vegetables, pulses and grains page, whose table is written between
/// `vegetable_table`'s comments.
const VEGETABLE_INDEX: &str = "docs/vegetables/index.md";
/// Where the mushrooms', fungi's and lichens' pages are, from the workspace root.
const FUNGUS_FOLDER: &str = "docs/fungi";
/// The Mushrooms, fungi and lichens page, whose table is written between
/// `fungus_table`'s comments.
const FUNGUS_INDEX: &str = "docs/fungi/index.md";
/// Where the weapons' pages are, from the workspace root: the Weapons page and
/// a folder per family.
const WEAPON_FOLDER: &str = "docs/weapons";
/// The Logs and kindling page, whose table of woods is written between
/// `wood_table`'s comments.
const LOGS_PAGE: &str = "docs/logs.md";
/// Where the ranged weapons' pages are, from the workspace root: the Ranged
/// weapons page and a folder per family.
const RANGED_FOLDER: &str = "docs/ranged-weapons";
/// Where the blunt weapons' pages are, from the workspace root: the Blunt
/// weapons page and a folder per family.
const BLUNT_FOLDER: &str = "docs/blunt-weapons";
/// Where the shields' pages are, from the workspace root: a folder per family
/// under the Shields page (`index.md`, written by hand).
const SHIELD_FOLDER: &str = "docs/shields";

pub fn run(root: &Path, args: &[String]) -> ExitCode {
    let pictures = match args {
        [] => false,
        [arg] if arg == "--pictures" => true,
        _ => {
            eprintln!("Usage:\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = write(root) {
        eprintln!("==> {error}");
        return ExitCode::FAILURE;
    }
    if pictures && let Err(error) = pictures::save(root) {
        eprintln!("==> {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Every page this writes, by its path from the root, with its text: the
/// herbs' pages and the Herbs page with its table put right, the same for
/// fruit and vegetables, and the weapons' pages.
pub(crate) fn pages(root: &Path) -> Result<Vec<(PathBuf, String)>, String> {
    let herbs = Herbs::built_in();
    let mut pages: Vec<_> = herb_page::pages(&herbs)
        .into_iter()
        .map(|(file, text)| (Path::new(HERB_FOLDER).join(file), text))
        .collect();
    let index = fs::read_to_string(root.join(HERB_INDEX))
        .map_err(|error| format!("Can't read {HERB_INDEX}: {error}"))?;
    pages.push((HERB_INDEX.into(), herb_table::put_in(&index, &herbs)?));
    let fruits = Fruits::built_in();
    let fruit_pages = fruit_page::pages(fruits).into_iter();
    pages.extend(fruit_pages.map(|(file, text)| (Path::new(FRUIT_FOLDER).join(file), text)));
    let index = fs::read_to_string(root.join(FRUIT_INDEX))
        .map_err(|error| format!("Can't read {FRUIT_INDEX}: {error}"))?;
    pages.push((
        FRUIT_INDEX.into(),
        fruit_table::put_in(&index, fruits, &herbs)?,
    ));
    let vegetables = Vegetables::built_in();
    let vegetable_pages = vegetable_page::pages(vegetables).into_iter();
    pages
        .extend(vegetable_pages.map(|(file, text)| (Path::new(VEGETABLE_FOLDER).join(file), text)));
    let index = fs::read_to_string(root.join(VEGETABLE_INDEX))
        .map_err(|error| format!("Can't read {VEGETABLE_INDEX}: {error}"))?;
    pages.push((
        VEGETABLE_INDEX.into(),
        vegetable_table::put_in(&index, vegetables)?,
    ));
    let fungi = Fungi::built_in();
    let fungus_pages = fungus_page::pages(fungi).into_iter();
    pages.extend(fungus_pages.map(|(file, text)| (Path::new(FUNGUS_FOLDER).join(file), text)));
    let index = fs::read_to_string(root.join(FUNGUS_INDEX))
        .map_err(|error| format!("Can't read {FUNGUS_INDEX}: {error}"))?;
    pages.push((FUNGUS_INDEX.into(), fungus_table::put_in(&index, fungi)?));
    let logs = fs::read_to_string(root.join(LOGS_PAGE))
        .map_err(|error| format!("Can't read {LOGS_PAGE}: {error}"))?;
    pages.push((LOGS_PAGE.into(), wood_table::put_in(&logs)?));
    let weapons = weapon_family::pages().into_iter();
    pages.extend(weapons.map(|(file, text)| (Path::new(WEAPON_FOLDER).join(file), text)));
    let blunt = blunt_family::pages().into_iter();
    pages.extend(blunt.map(|(file, text)| (Path::new(BLUNT_FOLDER).join(file), text)));
    let ranged = ranged_family::pages().into_iter();
    pages.extend(ranged.map(|(file, text)| (Path::new(RANGED_FOLDER).join(file), text)));
    let shields = shield_family::pages().into_iter();
    pages.extend(shields.map(|(file, text)| (Path::new(SHIELD_FOLDER).join(file), text)));
    Ok(pages)
}

/// The folders whose pages are all written by this, so a page in one that
/// isn't written any more is removed.
pub(crate) fn folders() -> Vec<PathBuf> {
    let families = weapon_family::FAMILIES.iter();
    let families = families.map(|family| Path::new(WEAPON_FOLDER).join(family.folder));
    let ranged = ranged_family::FAMILIES.iter();
    let ranged = ranged.map(|family| Path::new(RANGED_FOLDER).join(family.folder));
    let blunt = blunt_family::FAMILIES.iter();
    let blunt = blunt.map(|family| Path::new(BLUNT_FOLDER).join(family.folder));
    // Not the Shields page's own folder: its index is written by hand.
    let shields = shield_family::FAMILIES.iter();
    let shields = shields.map(|family| Path::new(SHIELD_FOLDER).join(family.folder));
    [
        HERB_FOLDER,
        FRUIT_FOLDER,
        VEGETABLE_FOLDER,
        FUNGUS_FOLDER,
        WEAPON_FOLDER,
        BLUNT_FOLDER,
        RANGED_FOLDER,
    ]
    .into_iter()
    .map(PathBuf::from)
    .chain(families)
    .chain(blunt)
    .chain(ranged)
    .chain(shields)
    .collect()
}

/// Writes every page, and removes pages in its folders it no longer writes.
fn write(root: &Path) -> Result<(), String> {
    let pages = pages(root)?;
    let entries = folders().into_iter().flat_map(|folder| {
        let found = fs::read_dir(root.join(&folder))
            .into_iter()
            .flatten()
            .flatten();
        found.map(move |entry| (folder.join(entry.file_name()), entry))
    });
    for (path, entry) in entries {
        let is_page = path.extension().is_some_and(|extension| extension == "md");
        if is_page && !pages.iter().any(|(page, _)| *page == path) {
            fs::remove_file(entry.path())
                .map_err(|error| format!("Can't remove {}: {error}", path.display()))?;
            println!("==> Removed {}", path.display());
        }
    }
    for (path, text) in &pages {
        let full = root.join(path);
        if let Some(folder) = full.parent() {
            fs::create_dir_all(folder)
                .map_err(|error| format!("Can't make {}: {error}", folder.display()))?;
        }
        if fs::read_to_string(&full).ok().as_deref() == Some(text.as_str()) {
            continue;
        }
        fs::write(&full, text)
            .map_err(|error| format!("Can't write {}: {error}", path.display()))?;
        println!("==> Wrote {}", path.display());
    }
    println!("==> {} wiki pages up to date", pages.len());
    Ok(())
}
