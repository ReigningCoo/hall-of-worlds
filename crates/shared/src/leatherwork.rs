//! Leatherwork's goods (leatherwork plan PR 4, owner 2026-12-01): one row
//! of steps at a Leatherworker's Bench (`crafting_bench::Craft::
//! LeatherBench`) or with carried tools, each with one of four tools, each
//! tool with its own sub-skill under Leatherwork: the Round Knife
//! (Clicking), Awl (Stitching), Last (Moulding) and Stamps (Tooling). On
//! the crafting rules (`shared::craft`): whatever is mainly leather is made
//! from leather stock (`shared::stock`, tanned by `shared::tanning`), sewn
//! with thread or sinew, with Smithing's buckles and rivets (`shared::part`),
//! hardened in hot water on the Last, and finished with oil or a potion.
//! Its parts, straps and leather cords (`LaceForm`), go to Smithing's plate
//! and Jewellery's necklaces. Drafts are its Templates
//! (`recipe::Craft::Leatherwork`). The order the server runs, tanning
//! included, is PR 5's (`order.rs`, `check.rs`, `shop.rs`, `run.rs`); the
//! panel is PR 6.

// Split into files (`cargo xtask lint` keeps files small).
mod check;
mod lace;
mod make;
mod making;
mod options;
mod order;
mod plan;
mod product;
mod run;
mod shop;
mod tool;

pub use check::{LeatherChecked, LeatherRefused, MakeChecked, TanJobChecked};
pub use lace::{CORD_GRAMS, LACE_LEATHERS, Lace, LaceForm, STRAP_GRAMS, roll_lace};
pub use make::{
    GRAMS_A_RIVET, LEAST_THREAD, LeatherUses, THREAD_PER_KG, WASTE_PERCENT, make, part_uses,
};
pub use making::{LeatherStep, MakeRefused, Making, SINEW, leather_of, thread_grams};
pub use options::{LEATHER_VESSEL, OPTIONS, draft_allowed, request_for, tool_kind};
pub use order::{LeatherJob, LeatherworkOrder, VatAsk};
pub use plan::{chance_steps, plan_making, rolled};
pub use product::{CORDS, PRODUCTS, Product};
pub use run::{
    FINISH_SECONDS, LEATHER_PRACTICE, TAN_SECONDS, learn_sub_skills, run_seconds, run_ticks,
};
pub use shop::Leathershop;
pub use tool::{CLICKING, LEATHERWORK, MOULDING, STITCHING, TOOLING, Tool};

#[cfg(test)]
mod making_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod tests;
