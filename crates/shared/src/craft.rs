//! The crafting rules every item craft builds on (crafting foundations PR 2,
//! owner 2026-12-01; plan `foundations-plan.md`): the shared sums (chance,
//! skill steps, luck: `sums.rs`, which Alchemy and Cooking use), work pieces
//! (an unstyled blank that is the next process's input, keeping what it will
//! become and its history), drafts (the design, kept in the recipe book),
//! which tool decides which option (a table each craft fills), the finishing
//! step making the item, quench liquids (a potion leaving a weak lasting
//! bonus), quality, materials used by grams plus waste, and heat for fired
//! benches. Rules only: each craft adds its own benches, tools, steps and
//! server.

mod draft;
mod finish;
mod heat;
mod history;
mod materials;
mod options;
mod order_size;
mod plan;
mod quality;
mod quench;
mod roll;
mod sums;
mod tool;
mod work;

pub use draft::{Draft, MOST_DRAFT_NAME};
pub use finish::{FinishRefused, finish, finish_seed};
pub use heat::{Heat, heat_at};
pub use history::WorkHistory;
pub use materials::{MaterialUse, Taken, least_material_quality, take_material};
pub use options::{Decides, OptionTable};
pub use order_size::{MOST_ORDER_ITEMS, MOST_ORDER_STEPS, named_twice, order_fits};
pub use plan::{Planned, StepUse, outcome, plan};
pub use quality::{least_quality, tool_tenths};
pub use quench::{QUENCH_PERCENT, Quench, Quenched};
pub use roll::{first_roll, roll_id};
pub use sums::{
    CERTAIN, LUCKY_ONCE, LUCKY_TWICE, chance, luck_steps, moved, skill_steps, square_root_up,
    steps_allowed, succeeds,
};
pub use tool::{ToolSkill, sub_root};
pub use work::{WORK_LABOUR_PERCENT, WorkForm, dev_work_piece, new_work_piece, rolled_from};

#[cfg(test)]
mod quench_tests;
#[cfg(test)]
mod tests;
