//! Bonuses: what worn items and effects (food, potions, dev tools) add to a
//! creature's attributes, the most Health and Mana, skills, and things only
//! bonuses give (restoring Health or Mana over time). See
//! `docs/context/shared/bonus.md`.
//!
//! Totals are always added up again from everything that gives one, then
//! rounded once, so nothing builds up from adding and taking away a piece at a
//! time. Integers only: amounts are thousandths.

mod death;
mod eating;
mod effect;
mod effects;
mod food;
mod gear;
mod gear_skills;
mod holds;
mod item;
mod later;
mod material;
mod quality;
mod raised;
mod stack;
mod stat;
mod totals;
mod worn;

pub use eating::{POISON_DRAIN, POISON_TICKS, eating, food_effect, poison};
pub use effect::{Cancel, Effect, EndsOn, Source};
pub use effects::Effects;
pub use food::{Food, Others, edible, food, is_food, may_eat, may_use_on_self, usable_on_self};
pub use gear::{
    CELL_BONUS, GEAR_STATS, GearStat, MOST_BONUS, PERCENT_BONUS, Places, RESTORE_BONUS,
    SKILL_LEVEL, places_of,
};
pub use gear_skills::gear_skills;
pub use holds::paralysed_for;
pub use item::{
    AGILITY_PER_KG, HAIR_SHIRT_WILL, MANA_PER_KG, TOUGHNESS_PER_KG, armour_grams, item_bonuses,
    quality_factor,
};
pub use later::{Later, Pending};
pub use material::{MaterialFactors, armour_material, material_factors};
pub use quality::{
    NEGATIVE_ODDS, is_unique, own_count, quality_bonuses, quality_steps, takes_quality_bonuses,
};
pub use raised::Raised;
pub use stat::{Amount, Bonus, PER_CENT, Stat};
pub use totals::{Sum, Totals, round_milli};

/// Thousandths in one whole unit of anything a bonus gives.
pub const MILLI: i64 = 1000;

#[cfg(test)]
mod food_tests;
#[cfg(test)]
mod quality_tests;
#[cfg(test)]
mod stack_tests;
#[cfg(test)]
mod tests;
