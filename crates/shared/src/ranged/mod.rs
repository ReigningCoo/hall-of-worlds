//! Ranged weapons shot or thrown by muscle alone (ranged weapons plan PR 1):
//! bows, crossbows, slings, darts, throwing clubs, boomerangs, bolas, nets,
//! lassos, blowguns and spear-throwers. A form is rolled once from a design's
//! row and kept. Thrown blades stay blades (`thrown_blade`). See
//! `docs/context/shared/ranged.md`.

mod design;
mod family;
mod form;
mod parts;
mod roll;
mod skill;
mod strength;
mod table;

pub use design::Design;
pub use family::Family;
pub use form::RangedForm;
pub use parts::{Construction, Profile, Spanning};
pub use roll::{roll_design, roll_ranged};
pub use skill::thrown_blade;
pub use strength::STRENGTH_METAL_PERCENT;

/// Every design, in the order they are rolled from.
pub fn designs() -> impl Iterator<Item = Design> {
    table::rows().map(|row| row.design)
}

/// Every material a family's main parts may be made of, for Give Item.
pub fn main_materials(family: Family) -> Vec<crate::material::Material> {
    let mut materials: Vec<_> = table::rows()
        .filter(|row| row.family == family && row.weight > 0)
        .flat_map(|row| row.mains.iter().map(|&(material, _)| material))
        .collect();
    materials.sort();
    materials.dedup();
    materials
}

#[cfg(test)]
mod tests;
