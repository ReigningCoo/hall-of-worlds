//! Tailoring's rules (tailoring plan PR 3, owner 2026-12-01): six tools,
//! each with its own sub-skill under Tailoring (`Tool`): Cards, Spindle,
//! Band Loom, Vat, Shears and Needle. On the crafting rules
//! (`shared::craft`): a process (`Process`) works raw fibre into thread
//! into cloth along a row of steps (carding or combing, spinning, plying,
//! weaving narrow cloth, dyeing with PR 2's Dye, fulling, felting), keeping
//! what it did on the stock (`Textile`); a making (`Making`) cuts a design
//! out of cloth and sews it, perhaps dyeing it or bathing it in a potion
//! after. Benches are PR 4's; the order the server runs
//! (`TailoringOrder`, `Inventory::check_tailoring`) PR 5's; the panel PR 6's.

// Split into files (`cargo xtask lint` keeps files small).
mod check;
mod cloth_ask;
mod dress;
mod dye_bath;
mod dye_needed;
mod make;
mod making;
mod options;
mod order;
mod plan;
mod process;
mod process_steps;
mod product;
mod run;
mod shop;
mod stage;
mod textile;
mod tool;
mod trim;

pub use check::{MakeChecked, ProcessChecked, TailorChecked, TailorRefused};
pub use cloth_ask::ClothAsk;
pub use dress::dress;
pub use dye_bath::{BOTTLE_ML, GRAMS_A_ML, bath, dye_in, ml_for};
pub use dye_needed::bottles_for;
pub use make::{LEAST_THREAD, OFFCUT_PERCENT, THREAD_PER_KG, TailorUses, make, offcuts, uses};
pub use making::{MOST_CLOTH, MakeRefused, Making, cloth_of};
pub use options::{OPTIONS, request_for};
pub use order::{TailorJob, TailoringOrder};
pub use plan::{HARD_UNTIL_ROOT, hard_steps, plan_making, plan_process, rolled};
pub use process::{Process, ProcessRefused, Processed, TailorStep};
pub use process_steps::{
    CARD_WASTE, FELT_WASTE, FULL_WASTE, PLY_WASTE, SPIN_WASTE, TOW_PERCENT, WEAVE_WASTE, spun_grade,
};
pub use product::{OTHERS, Product, padding_layers};
pub use run::{TAILOR_PRACTICE, WHEEL_SPEED, learn_sub_skills, run_seconds, run_ticks};
pub use shop::Tailorshop;
pub use stage::{Stage, fibre_of, textile_of};
pub use textile::{Grade, Prep, Textile};
pub use tool::{CARDING, CUTTING_OUT, DYEING, SEWING, SPINNING, TAILORING, Tool, WEAVING};
pub use trim::{GOLD_NET_GRAMS, GOLD_THREAD_GRAMS, fur_grams, gold_grams, is_fur, is_gold};

#[cfg(test)]
mod dye_needed_tests;
#[cfg(test)]
mod making_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod tests;
