//! `weapon_names`, `named_weapons`, `generic_names`, `head_materials` and
//! `tool_names`: every name a weapon of
//! one family may go by (for the skill tree, blunt weapons plan PR 2), what
//! its heads may be made of (Give Item's choices), and its work tools' names
//! (what a smith makes, PR 6).

use super::table::rows;
use super::{CELLS, Family, overlap};
use crate::material::Material;

/// Every name a weapon of this family may be called: its rows' names, best
/// known first, then the generic names of the cells its rows reach, each once.
pub fn weapon_names(family: Family) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    let family_rows: Vec<_> = rows().filter(|row| row.family == family).collect();
    for row in &family_rows {
        if !names.contains(&row.name) {
            names.push(row.name);
        }
    }
    for cell in &CELLS {
        let reached = family_rows.iter().any(|row| {
            row.build == cell.build
                && overlap(row.head, cell.head).is_some()
                && overlap(row.handle, cell.handle).is_some()
        });
        if reached && !names.contains(&cell.generic) {
            names.push(cell.generic);
        }
    }
    names
}

/// Every material a head of this family may be made of, in `Material`'s order.
pub fn head_materials(family: Family) -> Vec<Material> {
    let mut materials: Vec<Material> = (rows().filter(|row| row.family == family))
        .flat_map(|row| super::properties::head_materials(row, None))
        .map(|(material, _)| material)
        .collect();
    materials.sort();
    materials.dedup();
    materials
}

/// The names of this family's work tools (a hammer, a shovel, a threshing
/// flail...), in the table's order: what a smith makes of it (`shop`).
pub fn tool_names(family: Family) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    for row in rows().filter(|row| row.family == family && row.tool) {
        if !names.contains(&row.name) {
            names.push(row.name);
        }
    }
    names
}

/// The specific names of this family (its rows that aren't generic), in the
/// table's order, each once: the weapons with a page of their own in the wiki.
pub fn named_weapons(family: Family) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    for row in rows().filter(|row| row.family == family && !row.generic) {
        if !names.contains(&row.name) {
            names.push(row.name);
        }
    }
    names
}

/// The plain names a weapon of this family may go by: `weapon_names` less the
/// specific ones.
pub fn generic_names(family: Family) -> Vec<&'static str> {
    let named = named_weapons(family);
    let names = weapon_names(family).into_iter();
    names.filter(|name| !named.contains(name)).collect()
}
