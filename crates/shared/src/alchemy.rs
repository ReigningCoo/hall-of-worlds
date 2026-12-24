//! The Alchemy rules (Alchemy plan, owner, 2026-11-19: `docs/context/design/crafting.md`):
//! a process of apparatus steps, each with its own sub-skill; its chance, the
//! product (dilution only at the end, doses kept in hundredths until then), its
//! quality, what the preview shows and what a success teaches. Pure functions
//! on whole numbers, so the client's preview matches the server. The Mortar
//! reuses brewing's rules (`brewing::ground_doses`). Also what the server runs
//! (PR 3): the order as asked for, the Paste and Powder items, timing, practice and the
//! sub-skills learned on carrying an apparatus. Not the panel.

mod alembic;
mod apparatus;
mod batch;
mod cupel;
mod dye;
mod formula;
mod learn;
mod mix;
mod mortar;
mod order;
mod order_mortar;
mod outcome;
mod paste;
mod pelican;
mod plan;
mod process;
mod quality;
mod recognise;
mod retort;
mod run;
mod salt;
mod size;
mod skills;
mod solid;
mod transform;
mod wanted;

pub use crate::craft::{CERTAIN, chance, square_root_up, steps_allowed, succeeds};
pub use crate::craft::{LUCKY_ONCE, LUCKY_TWICE, luck_steps, moved};
pub use alembic::{STRENGTH_A_DIVISION, reduced_by};
pub use apparatus::{Apparatus, CALCINING, CIRCULATING, DISTILLING, FILTERING, GRINDING, INFUSING};
pub use batch::ALCOHOL_A_BOTTLE;
pub use cupel::POWDER_PERCENT;
pub use dye::{ALUM_A_STONE, BOTTLES_A_DYESTUFF, DYE_PURITY};
pub use formula::{Formula, FormulaRefused, FormulaStep, HerbKey, MOST_FORMULA_STEPS, MOST_HERBS};
pub use learn::{Known, Lesson, Seen, lesson, preview};
pub use mix::{HUNDREDTHS, Mix, boosted};
pub use mortar::{Contribution, TINCTURE_PERCENT};
pub use order::{AlchemyOrder, Checked, MOST_REPEATS, OrderRefused, OrderStep};
pub use outcome::{Outcome, outcome};
pub use paste::{PASTE_GRAMS, POWDER_GRAMS, new_mixture};
pub use pelican::{CIRCULATION_PERCENT, circulated_quality, worked_quality};
pub use plan::{Planned, Product, plan};
pub use process::{Form, Process, RETORT_UNITS, Refused, Solvent, Step, Stored};
pub use quality::{least_quality, skill_steps};
pub use recognise::{recognises, seen_on_item};
pub use run::{HERB_PRACTICE, STEP_PRACTICE, learn_sub_skills, run_seconds, run_ticks};
pub use salt::{SALT_GRAMS, new_salt};
pub use skills::AlchemySkills;
pub use solid::{LEAN_PERCENT, MERCURY_GRAMS, SULPHUR_GRAMS, Solid, new_solid};
pub use transform::{TRANSFORMATIONS, Transformation, made_from, transformation};
pub use wanted::{Wanted, same_kind, source_takes};

#[cfg(test)]
mod alembic_tests;
#[cfg(test)]
mod cupel_tests;
#[cfg(test)]
mod dirty_tests;
#[cfg(test)]
mod dye_tests;
#[cfg(test)]
mod formula_tests;
#[cfg(test)]
mod fungus_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod pelican_tests;
#[cfg(test)]
mod recognise_tests;
#[cfg(test)]
mod solid_tests;
#[cfg(test)]
mod tests;
