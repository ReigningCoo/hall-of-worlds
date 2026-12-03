//! Smithing (smithing plan, owner 2026-12-01): one row of steps, as
//! Alchemy's and Woodwork's, each a tool (`Step`), drawing on a mix of three
//! general sub-skills (Precision, Power, Endurance) and checked against
//! three product ones (Weaponsmithing, Armoursmithing, Blacksmithing) when
//! a pattern is used. PR 1 is its data: the steps and their tools, the
//! sub-skills, what each metal asks of a smith (`metal.rs`) and the carried
//! Small Anvil's limit. The Forge (`crafting_bench::Craft::Forge`) holds the
//! full anvil, slack tub and grindstone. PR 2 its rules, on `shared::craft`:
//! blanks and their routes, which step decides which option, metals'
//! hardening, the quench, alloying, pattern-welded ingots, waste and times,
//! the checks both sides make, chance and quality, and what each process
//! gives. PR 3 the order a smith sends (`SmithingOrder`), checked against
//! what is carried and the Forge (`check_smithing`), practice and learning.
//! PR 6 its tools and hardware (`Hardware`): plain items from a Bar, keys
//! filed to a carried key's lock.

// Split into files (`cargo xtask lint` keeps files small).
mod alloy;
mod blank;
mod check;
mod hammer;
mod hardware;
mod ingots;
mod learn;
mod make;
mod metal;
mod metal_rules;
mod options;
mod order;
mod order_check;
mod order_ingots;
mod order_make;
mod pattern;
mod plan;
mod quench;
mod run;
mod skills;
mod smithy;
mod step;

pub use alloy::{
    ALLOY_STEPS, AlloyRefused, BRASS_ZINC, BRONZE_TIN, STEEL_KINDLING_PER_KG, alloy, alloyed_grams,
    steel, steel_kindling,
};
pub use blank::{Blank, Route};
pub use check::{
    ForgeHeat, SmithRefused, SmithStep, check_finishing, check_shaping, check_work, steps_of,
};
pub use hammer::{SMITHS_HAMMERS, is_smiths_hammer};
pub use hardware::{HARDWARE, Hardware, check_metal, filed_to, key_lock};
pub use ingots::{alloy_ingot, alloy_of, check_weld, ingot_of, weld_ingot};
pub use learn::{SMITH_PRACTICE, learn_sub_skills};
pub use make::{blank_grams, completed, ingot_use, product_grams, shaped};
pub use metal::{MetalNeeds, metal_needs};
pub use metal_rules::{
    COLD_WORK_LIMIT, Hardening, cracks_at, hardening, is_copper_family, work_hardened, works_cold,
};
pub use options::{OPTIONS, request_for, step_tools, used_tools};
pub use order::{SmithWork, SmithingOrder};
pub use order_check::{OrderRefused, SmithChecked, SmithInputs};
pub use pattern::{
    FOLD_PER_MILLE, HELPFUL_FOLDS, MOST_FOLDS, PATTERN_VALUE_PERCENT, POOR_WELD_PER_MILLE,
    POOR_WELD_VALUE_PERCENT, Pattern, pattern_steps, stronger, welded,
};
pub use plan::{
    COLD_WORK_STEPS, ENDURANCE_PER_FOLD, FOLDS_A_HALVING, Work, fold_halvings, metal_steps,
    plan_smithing, skill_halvings, step_root,
};
pub use quench::{quench_failed, quench_fails, quench_holds, quench_risk, quench_steps};
pub use run::{
    FOLD_SECONDS, FOLD_WASTE_PERCENT, FORGE_WASTE_PERCENT, FOUND_WASTE_PERCENT, GRAMS_A_SECOND,
    LEAST_STEP_SECONDS, MAIL_TIMES, MOST_WASTE_PERCENT, SHARPEN_WASTE_PERCENT, STEP_SECONDS,
    TEMPER_SECONDS, run_seconds, waste_percent,
};
pub use skills::{
    ARMOURSMITHING, BLACKSMITHING, ENDURANCE, GENERAL, POWER, PRECISION, PRODUCTS, SMITHING,
    WEAPONSMITHING,
};
pub use smithy::Smithy;
pub use step::Step;

/// The most metal the carried Small Anvil works, in grams (owner's "about
/// 500 g"): knives, arrowheads, rivets, buckles, nails, keys, repairs. Larger
/// pieces need a Forge's full anvil.
pub const SMALL_ANVIL_GRAMS: u32 = 500;

#[cfg(test)]
mod hardware_tests;
#[cfg(test)]
mod making_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod parts_tests;
#[cfg(test)]
mod rules_tests;
#[cfg(test)]
mod tests;
