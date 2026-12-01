//! `weapon_names` and `head_materials`: every name a weapon of one family may
//! go by (for the skill tree, blunt weapons plan PR 2), and what its heads may
//! be made of (Give Item's choices).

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
