//! Tanning (leatherwork plan PR 3, owner 2026-12-01): one step and a wait.
//! An unrotted hide goes into a Tannery's Vat (`crafting_bench::Craft::
//! Tannery`, its own, as a hearth's Oven) with what goes in with it, and
//! after a wait on world time comes out as leather stock (`shared::stock`)
//! of a tannage decided by what went in:
//!
//! - Tanbark gives Leather;
//! - Alum, Salt, Flour and Egg give Suede;
//! - a brain, or oil (a bottle of any oil, or an animal's fat), gives Buff
//!   Leather;
//! - a pelt (`livestock::Cure::Pelt`) with Alum gives Fur, keeping its hair;
//! - Ash alone gives Rawhide, or Parchment if asked.
//!
//! What goes in is measured in grams a kilogram of hide (`Agent::per_kg`).
//! The chance and quality are the shared sums (`shared::craft`): the
//! Leatherwork skill for the chance, the hide's quality moved by the Tanning
//! sub-skill and the bench's 10%. The server keeps soaking hides (`Soaking`)
//! and runs the clock (leatherwork plan PR 5).

// Split into files (`cargo xtask lint` keeps files small).
mod agent;
mod check;
mod hide;
mod plan;
mod soak;
mod tannage;
mod vat;

pub use agent::{Agent, OIL_GRAMS, grams_each, grams_in};
pub use check::{Taken, TanChecked, TanRefused, Tanning};
pub use hide::{TanHide, hide_rotten, rotten_at};
pub use plan::{WORK_STEPS, plan_tanning, rolled};
pub use soak::Soaking;
pub use tannage::{HOUR_MINUTES, tannage, wait_minutes, yield_percent};
pub use vat::{VAT_HIDES, VatHide, has_room, seen_in, take_ready};

/// The Leatherwork skill's path: a branch since this PR, its path kept so
/// practice saved on it stays.
pub const LEATHERWORK: &str = "crafting/leatherwork";
/// The Tanning sub-skill's path: the Tannery's own step.
pub const TANNING: &str = "crafting/leatherwork/tanning";

/// What one Tanbark weighs (a strip of ground oak bark), in grams.
pub const TANBARK_GRAMS: u32 = 250;
/// What one Alum weighs (a lump), in grams.
pub const ALUM_GRAMS: u32 = 50;

/// Practice a tanning gives Tanning, as a woodwork step's (`woodwork::
/// WOOD_PRACTICE`): the sub-skill is learned by tanning.
pub const TAN_PRACTICE: u32 = 8;

#[cfg(test)]
mod tests;
