//! Woodwork (woodwork plan, owner 2026-12-01): one row of steps, as
//! Alchemy's, each with one of seven tools, each tool with its own sub-skill
//! under Woodwork (PR 1). The rules (PR 2), on the crafting rules
//! (`shared::craft`): processing logs into wood stock cut as Boards, Staves,
//! Billets and Shafts (offcuts back as kindling), green wood seasoning on
//! world time, what is made from a draft (all-wood things, wooden blunt
//! weapons since PR 8, and with Smithing's metal parts since PR 10), which
//! tool decides which option, the order both sides check, its chance and
//! quality, and the finished item with its finish of oil or a potion and a
//! cask's toast. The Workbench (`crafting_bench::Craft::Workbench`) holds
//! the tools and has the Lathe.

// Split into files (`cargo xtask lint` keeps files small).
mod blank;
mod blunt;
mod check;
mod fitted;
mod gather;
mod make;
mod making;
mod metal;
mod options;
mod order;
mod plan;
mod processing;
mod product;
mod run;
mod seasoning;
mod shield;
mod tool;
mod wood_piece;
mod workshop;

pub use blank::{Blank, WoodCut};
pub use blunt::{BLUNT_ROLL_WOOD, blunt_in_wood};
pub use check::{MakeChecked, ProcessChecked, WoodChecked, WoodRefused};
pub use fitted::{FITTED, Fit, HAFTED, part_form};
pub use gather::{Gathered, taking_from};
pub use make::{Made, WASTE_PERCENT, make, part_uses};
pub use making::{MakeRefused, Making, Place, WoodStep, parts_of};
pub use metal::{check_metal, fit_metal, fitted_draft, is_hafted, material_for, metal_grams};
pub use options::{OPTIONS, WOODEN_HEADS, head_allowed, request_for, tool_kind};
pub use order::{WoodworkOrder, Work};
pub use plan::{
    AWAY_BEST, FITTED_STEPS, GREEN_STEPS, HARDENED_STEPS, RIVEN_STEPS, capped, chance_steps,
    plan_making, rolled, wood_steps,
};
pub use processing::{GREEN_PERCENT, ProcessRefused, Processed, Processing, process, processing};
pub use product::{PRODUCTS, Product};
pub use run::{FINISH_SECONDS, WOOD_PRACTICE, learn_sub_skills, run_seconds, run_ticks};
pub use seasoning::{DAY_MINUTES, LOG_MM, MM_A_DAY, game_day, is_green, made_day, season_days};
pub use shield::{SHIELD_ROLL_WOOD, shield_in_wood};
pub use tool::{
    CARVING, HEWING, JOINERY, MALLET, RIVING, SAWING, SHAVING, TURNING, Tool, WOODWORK, is_mallet,
};
pub use wood_piece::{
    LEAST_PIECE_GRAMS, kindling_pieces, new_wood_piece, offcuts, piece_grams, wood_of,
};

pub use workshop::{ToolFrom, Workshop};

#[cfg(test)]
mod blunt_tests;
#[cfg(test)]
mod furniture_tests;
#[cfg(test)]
mod making_tests;
#[cfg(test)]
mod metal_tests;
#[cfg(test)]
mod processing_tests;
#[cfg(test)]
mod run_tests;
#[cfg(test)]
mod shield_tests;
#[cfg(test)]
mod tests;
