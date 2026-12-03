//! Alloying and refining in the smith's Crucible (owner, 2026-12-01): copper
//! with tin makes bronze, copper with zinc brass, and iron with charcoal
//! steel (kindling stands in for charcoal until there is some). A Found step
//! at a lit forge, losing a little as casting does.

use super::{FOUND_WASTE_PERCENT, Step};
use crate::material::Material;

/// Tin's share in bronze, in percent: below, little better than copper;
/// above, brittle (the research's "over 25% tin brittle").
pub const BRONZE_TIN: (u32, u32) = (5, 25);
/// Zinc's share in brass, in percent.
pub const BRASS_ZINC: (u32, u32) = (10, 40);
/// Kindling burnt with iron for steel: a piece a kilogram of iron, rounded
/// up (Claude's first guess, for charcoal's cementation).
pub const STEEL_KINDLING_PER_KG: u32 = 1;

/// Why two metals don't alloy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlloyRefused {
    /// No alloy of these two.
    NoAlloy,
    /// Too little of the second metal for the alloy.
    TooLittle,
    /// Too much of it: brittle, or not the alloy.
    TooMuch,
    /// Not enough kindling for steel.
    Kindling,
}

/// What two ingots in the Crucible make: bronze or brass from copper and tin
/// or zinc in the right shares (in either order).
pub fn alloy(a: (Material, u32), b: (Material, u32)) -> Result<Material, AlloyRefused> {
    let (copper, other) = match (a.0, b.0) {
        (Material::Copper, _) => (a, b),
        (_, Material::Copper) => (b, a),
        _ => return Err(AlloyRefused::NoAlloy),
    };
    let (made, (least, most)) = match other.0 {
        Material::Tin => (Material::Bronze, BRONZE_TIN),
        Material::Zinc => (Material::Brass, BRASS_ZINC),
        _ => return Err(AlloyRefused::NoAlloy),
    };
    let share = other.1 * 100 / (copper.1 + other.1).max(1);
    match share {
        _ if share < least => Err(AlloyRefused::TooLittle),
        _ if share > most => Err(AlloyRefused::TooMuch),
        _ => Ok(made),
    }
}

/// The kindling steel needs from `iron_grams` of iron.
pub fn steel_kindling(iron_grams: u32) -> u32 {
    iron_grams.div_ceil(1000) * STEEL_KINDLING_PER_KG
}

/// Steel from iron with `kindling` pieces burnt as charcoal.
pub fn steel(iron: Material, iron_grams: u32, kindling: u32) -> Result<Material, AlloyRefused> {
    if iron != Material::Iron {
        return Err(AlloyRefused::NoAlloy);
    }
    match kindling >= steel_kindling(iron_grams) {
        true => Ok(Material::Steel),
        false => Err(AlloyRefused::Kindling),
    }
}

/// What an alloy weighs from `grams` of metal put in: casting's waste off.
pub fn alloyed_grams(grams: u32) -> u32 {
    grams * (100 - FOUND_WASTE_PERCENT) / 100
}

/// The steps alloying takes: one Found.
pub const ALLOY_STEPS: [Step; 1] = [Step::Found];
