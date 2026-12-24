//! Glassblowing (glass and pottery plan, owner 2026-12-01; the plan is
//! `docs/context/design/crafting.md`): two processes on `shared::craft`, each
//! a row of steps with a tool, each tool with its own sub-skill under
//! Crafting › Glassblowing. Melting (`Melt`): the Glass Pot takes Sand, a
//! flux (`Flux`: Ash green, Soda clear, Lead crystal), Lime, cullet and a
//! colourant, and gives Glass stock by grams and colour. Blowing
//! (`Blowing`): the Blowing Iron (free or into a mould), the Jacks, the
//! Pontil and the Glass Furnace's own lehr make a draft's bottle, vessel or
//! apparatus (`PRODUCTS`) from a piece of glass, the moil back as cullet.
//! Both only at a lit Glass Furnace (`crafting_bench::Craft::GlassFurnace`)
//! or a town's. Glass's goods are `shared::glass`. PR 4 the order the server
//! runs (`GlassblowingOrder`, `Glassworks`, `Inventory::check_glassblowing`).

// Split into files (`cargo xtask lint` keeps files small).
mod blow_plan;
mod blowing;
mod flux;
mod learn;
mod make;
mod melt;
mod melt_plan;
mod options;
mod order;
mod order_check;
mod product;
mod run;
mod skills;
mod tool;

pub use blow_plan::{
    GREEN_STEPS, MOULD_STEPS, UNANNEALED_HALVINGS, UNANNEALED_STEPS, blow_history, glass_steps,
    plan_blowing, rolled,
};
pub use blowing::{BlowRefused, Blowing, GlassStep};
pub use flux::{ASH_PER_SAND, Flux, LEAD_PER_SAND, SODA_PER_SAND};
pub use learn::learn_sub_skills;
pub use make::{Blown, LEAST_CULLET_GRAMS, MOIL_PERCENT, blow, glass_use};
pub use melt::{
    CULLET_LOSS_PERCENT, GOLD_PER_KG, MELT_YIELD_PERCENT, Melt, MeltChecked, MeltRefused,
    NO_LIME_STEPS, OFF_COLOUR_STEPS,
};
pub use melt_plan::{colour_halvings, glass_piece, melted, plan_melt};
pub use options::{OPTIONS, request_for};
pub use order::{GlassJob, GlassblowingOrder};
pub use order_check::{BlowParts, GlassChecked, GlassOrderRefused, Glassworks, MeltParts};
pub use product::{GLASS_VESSELS, PRODUCTS, Product};
pub use run::{GLASS_PRACTICE, MELT_SECONDS_A_KG, blow_seconds, melt_seconds, ticks};
pub use skills::{ANNEALING, BLOWING, FINISHING, GLASSBLOWING, MELTING, SHAPING, SUB_SKILLS};
pub use tool::Tool;

#[cfg(test)]
mod blow_tests;
#[cfg(test)]
mod melt_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod tests;
