//! Smithing (smithing plan, owner 2026-12-01): one row of steps, as
//! Alchemy's and Woodwork's, each a tool (`Step`), drawing on a mix of three
//! general sub-skills (Precision, Power, Endurance) and checked against
//! three product ones (Weaponsmithing, Armoursmithing, Blacksmithing) when
//! a pattern is used. PR 1 is its data: the steps and their tools, the
//! sub-skills, what each metal asks of a smith (`metal.rs`) and the carried
//! Small Anvil's limit. The Forge (`crafting_bench::Craft::Forge`) holds the
//! full anvil, slack tub and grindstone; the rules come in PR 2.

// Split into files (`cargo xtask lint` keeps files small).
mod hammer;
mod metal;
mod skills;
mod step;

pub use hammer::{SMITHS_HAMMERS, is_smiths_hammer};
pub use metal::{MetalNeeds, metal_needs};
pub use skills::{
    ARMOURSMITHING, BLACKSMITHING, ENDURANCE, GENERAL, POWER, PRECISION, PRODUCTS, SMITHING,
    WEAPONSMITHING,
};
pub use step::Step;

/// The most metal the carried Small Anvil works, in grams (owner's "about
/// 500 g"): knives, arrowheads, rivets, buckles, nails, keys, repairs. Larger
/// pieces need a Forge's full anvil.
pub const SMALL_ANVIL_GRAMS: u32 = 500;

#[cfg(test)]
mod tests;
