//! Repair (durability plan PR 5, owner): wear undone up to the ceiling,
//! never past it (decay is never undone), with the right tools and by the
//! matching sub-skill; crafting tools only cleaned, quickly and for
//! nothing. How each item is mended (`method.rs`), the tools and materials
//! it needs (`tools.rs`), the repair worked out (`plan.rs`) and carried out
//! (`apply.rs`), and the progress bar's words (`words.rs`). The server's
//! `connections/bench/repair.rs` runs it as the Repair ability.

mod apply;
mod every;
mod method;
mod plan;
mod tools;
mod words;

pub use apply::{Repaired, apply_repair};
pub use method::{Method, method};
pub use plan::{
    CLEAN_SECONDS, REPAIR_SECONDS, REPAIR_SECONDS_FULL, RepairAt, RepairPlan, RepairRefused,
    can_repair_carried, choose_repair, material_grams, plan_repair, repaired_to,
};
pub use tools::{RepairMaterial, RepairTool};
pub use words::repair_words;

#[cfg(test)]
mod tests;
