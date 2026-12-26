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
//! filed to a carried key's lock. PR 7 its weapons: blades of any smithing
//! metal hilted at Fit with wood and leather (`hilt.rs`), whole blunt
//! weapons, a pattern-welded ingot's strength carried into what it makes.
//! PR 8 its plate: armour from a sheet strapped and riveted at Fit
//! (`strap.rs`), its style and dye decided by the vise. PR 9 its mail,
//! scale and lamellar: rings woven by the mail pliers, which decide mail's
//! links, weave and rings; scales punched and dished at the swage block;
//! scales backed and riveted, lamellae laced, ring mail sewn at Fit
//! (`fitting.rs`).

// Split into files (`cargo xtask lint` keeps files small).
mod alloy;
mod blank;
mod check;
mod fitting;
mod hammer;
mod hardware;
mod hilt;
mod ingots;
mod learn;
mod make;
mod metal;
mod metal_rules;
mod options;
mod order;
mod order_check;
mod order_hilt;
mod order_ingots;
mod order_make;
mod pattern;
mod plan;
mod quench;
mod run;
mod scales;
mod skills;
mod smithy;
mod step;
mod strap;
mod trap;
mod weigh;

pub use alloy::{
    ALLOY_STEPS, AlloyRefused, BRASS_ZINC, BRONZE_TIN, STEEL_KINDLING_PER_KG, alloy, alloyed_grams,
    steel, steel_kindling,
};
pub use blank::{Blank, Route, made_whole};
pub use check::{
    ForgeHeat, SmithRefused, SmithStep, check_finishing, check_shaping, check_work, steps_of,
};
pub use fitting::{Fitting, backed, fitting_use};
pub use hammer::{SMITHS_HAMMERS, is_smiths_hammer};
pub use hardware::{HARDWARE, Hardware, check_metal, filed_to, key_lock};
pub use hilt::{
    Hilt, HiltOf, HiltRefused, HiltTaken, HiltUse, LEAST_WRAP, WRAP_MM_PER_GRAM, hilt_use, hilted,
};
pub use ingots::{alloy_ingot, alloy_of, check_weld, ingot_of, plain_ingot, weld_ingot};
pub use learn::{SMITH_PRACTICE, learn_sub_skills};
pub use make::{blank_grams, completed, ingot_use, patterned, product_grams, shaped};
pub use metal::{MetalNeeds, metal_needs};
pub use metal_rules::{
    COLD_WORK_LIMIT, Hardening, cracks_at, hardening, is_copper_family, work_hardened, works_cold,
};
pub use options::{OPTIONS, request_for, step_tools, used_tools};
pub use order::{SmithWork, SmithingOrder};
pub use order_check::{OrderRefused, SmithChecked, SmithInputs};
pub use pattern::{
    FOLD_PER_MILLE, HELPFUL_FOLDS, LEAST_STRONGER_PERCENT, MOST_FOLDS, PATTERN_VALUE_PERCENT,
    POOR_WELD_PER_MILLE, POOR_WELD_VALUE_PERCENT, Pattern, pattern_steps, stronger, welded,
};
pub use plan::{
    COLD_WORK_STEPS, ENDURANCE_PER_FOLD, FOLDS_A_HALVING, Work, fold_halvings, metal_steps,
    plan_smithing, skill_halvings, step_root,
};
pub use quench::{quench_failed, quench_fails, quench_holds, quench_risk, quench_steps};
pub use run::{
    DRAW_TIMES, FOLD_SECONDS, FOLD_WASTE_PERCENT, FORGE_WASTE_PERCENT, FOUND_WASTE_PERCENT,
    GRAMS_A_SECOND, LEAST_STEP_SECONDS, MAIL_GRAMS_A_SECOND, MAIL_SECONDS, MOST_MAIL_SECONDS,
    MOST_WASTE_PERCENT, SHARPEN_WASTE_PERCENT, STEP_SECONDS, TEMPER_SECONDS, run_seconds,
    waste_percent,
};
pub use scales::{check_shaping_of, work_needs, workable};
pub use skills::{
    ARMOURSMITHING, BLACKSMITHING, ENDURANCE, GENERAL, POWER, PRECISION, PRODUCTS, SMITHING,
    WEAPONSMITHING,
};
pub use smithy::Smithy;
pub use step::Step;
pub use strap::{
    GRAMS_A_RIVET, GRAMS_A_STRAP, LEAST_RIVETS, LEAST_STRAPS, StrapUse, strap_use, strapped,
};
pub use trap::trap_finish;
pub use weigh::{finishing_draft, grams_to_shape, holds_enough};

/// The most metal the carried Small Anvil works, in grams (owner's "about
/// 500 g"): knives, arrowheads, rivets, buckles, nails, keys, repairs. Larger
/// pieces need a Forge's full anvil.
pub const SMALL_ANVIL_GRAMS: u32 = 500;

#[cfg(test)]
mod hardware_tests;
#[cfg(test)]
mod mail_tests;
#[cfg(test)]
mod making_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod parts_tests;
#[cfg(test)]
mod plate_tests;
#[cfg(test)]
mod rules_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod weapons_tests;
#[cfg(test)]
mod weigh_tests;
