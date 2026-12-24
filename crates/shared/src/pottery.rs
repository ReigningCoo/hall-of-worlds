//! Pottery (glass and pottery plan, owner 2026-12-01; the plan is
//! `docs/context/design/crafting.md`): two processes on `shared::craft`, each
//! a row of steps with a tool, each tool with its own sub-skill under
//! Crafting › Pottery. Forming (`Forming`): the Wedging Wire (clay of a body
//! with Sand or Grog as temper), the Potter's Wheel's own wheel (the kind and
//! size) and the Turning Tool make a Greenware work piece, only at a Potter's
//! Wheel. Firing (`Firing`): the Kiln dries and bisque-fires it, then
//! perhaps the Glaze Mop lays a glaze on (`Glazing`: lead, tin, ash, or
//! celadon) and the Kiln fires it again (salt thrown in instead), giving a
//! draft's cup, jug, tankard, flask, bowl, mortar, cupel or crucible
//! (`PRODUCTS`), only at a lit Kiln. Pottery's goods are `shared::clay`. PR 4
//! the order the server runs (`PotteryOrder`, `Potshop`,
//! `Inventory::check_pottery`).

// Split into files (`cargo xtask lint` keeps files small).
mod fire_make;
mod fire_plan;
mod firing;
mod form_make;
mod form_plan;
mod forming;
mod glazing;
mod learn;
mod options;
mod order;
mod order_check;
mod product;
mod run;
mod shape;
mod skills;
mod tool;
mod weight;

pub use fire_make::{GlazeUse, fire, fire_use};
pub use fire_plan::{UNGLAZED_STEPS, fire_history, fire_steps, plan_firing};
pub use firing::{FireRefused, Firing};
pub use form_make::{CLAY_PER_TEMPER, CLAY_WASTE_PERCENT, ClayUse, clay_use, form};
pub use form_plan::{
    PORCELAIN_STEPS, TEMPERED_PORCELAIN_STEPS, UNTEMPERED_STEPS, UNWEDGED_HALVINGS, UNWEDGED_STEPS,
    form_history, form_materials, form_steps, plan_forming, rolled,
};
pub use forming::{FormRefused, Forming, PotStep, Temper};
pub use glazing::{GLAZE_PER_KG, Glazing, SALT_PER_KG};
pub use learn::learn_sub_skills;
pub use options::{OPTIONS, WHEEL_DECIDES, request_for};
pub use order::{PotJob, PotteryOrder};
pub use order_check::{PotChecked, PotOrderRefused, PotParts, Potshop};
pub use product::{CLAY_VESSELS, PRODUCTS, Product};
pub use run::{DRYING_SECONDS, POTTERY_PRACTICE, fire_seconds, form_seconds, ticks};
pub use shape::PotShape;
pub use skills::{FIRING, GLAZING, POTTERY, SUB_SKILLS, THROWING, TURNING, WEDGING};
pub use tool::Tool;
pub use weight::{finishing_draft, fired_grams};

#[cfg(test)]
mod fire_tests;
#[cfg(test)]
mod form_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod tests;
