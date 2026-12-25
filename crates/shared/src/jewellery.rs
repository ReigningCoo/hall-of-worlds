//! Jewellery (jewellery plan, owner 2026-12-01): rings, necklaces and cut
//! gems made along two rows of steps, as Cooking's, each a tool with its own
//! sub-skill under Jewellery. PR 1 is its data: the eight tools (`Tool`:
//! Smithing's Crucible and Draw Plate, the Jeweller's Hammer, Pliers,
//! Blowpipe, Graver and Burnisher, and the Lapidary Wheel's own Lap), their
//! sub-skills (`skills.rs`) and learning them by carrying a tool. The
//! benches are `crafting_bench`'s Jeweller's Bench and Lapidary Wheel, gems'
//! hardness `material::Material::hardness`, the abrasives `stock::Stock::
//! Abrasive`. PR 2 its rules, on `shared::craft`: steps in two rows with a
//! join (`JewelStep`), blanks (`Blank`) and what a design needs (`Parts`),
//! which step decides which option (`OPTIONS`, `request_for`), cutting gems
//! by hardness (`cutting.rs`), setting and unsetting (`setting.rs`), heat
//! (`Heat`), the process checked (`JewelWork::check`), what it takes
//! (`uses`), its chance and quality (`plan_jewellery`), waste and times
//! (`run.rs`) and what it gives (`make.rs`). PR 3 the order the server runs
//! (`JewelleryOrder`, `Jewelshop`, `Inventory::check_jewellery`).

// Split into files (`cargo xtask lint` keeps files small).
mod blank;
mod check;
mod cutting;
mod lanes;
mod learn;
mod make;
mod options;
mod order;
mod order_check;
mod parts;
mod plan;
mod rows;
mod run;
mod setting;
mod shop;
mod skills;
mod step;
mod tool;
mod uses;
mod work;

pub use blank::Blank;
pub use check::{FINISHING_TOOLS, JOINING_TOOLS};
pub use cutting::{
    Cutting, DIAMOND_DUST_GRAMS, EMERY_GRAMS, SLOW_TIMES, abrasive_grams, cut_gem, cut_size,
    cutting, is_cut, rough_of,
};
pub use learn::learn_sub_skills;
pub use make::{blank_piece, cut_stone, made_blanks, made_item, reset};
pub use options::{OPTIONS, request_for, tool_kinds};
pub use order::JewelleryOrder;
pub use order_check::{JewelChecked, JewelOrderRefused};
pub use parts::{Main, Parts};
pub use plan::{history_before, plan_jewellery, rolled, row_histories};
pub use rows::{Rows, split};
pub use run::{
    CAST_WASTE_PERCENT, CHAIN_TIMES, DRAW_WASTE_PERCENT, ENGRAVE_WASTE_PERCENT, JEWEL_PRACTICE,
    LEAST_STEP_SECONDS, run_seconds, run_ticks, waste_percent,
};
pub use setting::{SetRefused, places_for, set_gems, set_made, settings_mut, settings_of, unset};
pub use shop::Jewelshop;
pub use skills::{
    BURNISHING, CASTING, ENGRAVING, FORMING, GEM_CUTTING, JEWELLERY, LINKING, SOLDERING,
    SUB_SKILLS, WIREDRAWING,
};
pub use step::{JewelStep, Row, tools_of};
pub use tool::Tool;
pub use uses::{JewelUses, blank_grams, is_cord, uses, usual};
pub use work::{Heat, JewelJob, JewelRefused, JewelWork, Lane};

#[cfg(test)]
mod blanks_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod rules_tests;
#[cfg(test)]
mod tests;
