//! Jewellery (jewellery plan, owner 2026-12-01): rings, necklaces and cut
//! gems made along rows of steps, as Cooking's, each a tool with its own
//! sub-skill under Jewellery. PR 1 is its data: the eight tools (`Tool`:
//! Smithing's Crucible and Draw Plate, the Jeweller's Hammer, Pliers,
//! Blowpipe, Graver and Burnisher, and the Lapidary Wheel's own Lap), their
//! sub-skills (`skills.rs`) and learning them by carrying a tool. The
//! benches are `crafting_bench`'s Jeweller's Bench and Lapidary Wheel, gems'
//! hardness `material::Material::hardness`, the abrasives `stock::Stock::
//! Abrasive`. The rules come in PR 2.

// Split into files (`cargo xtask lint` keeps files small).
mod learn;
mod skills;
mod tool;

pub use learn::learn_sub_skills;
pub use skills::{
    BURNISHING, CASTING, ENGRAVING, FORMING, GEM_CUTTING, JEWELLERY, LINKING, SOLDERING,
    SUB_SKILLS, WIREDRAWING,
};
pub use tool::Tool;

#[cfg(test)]
mod tests;
