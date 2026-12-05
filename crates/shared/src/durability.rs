//! Durability (durability plan, owner 2026-12-03; `docs/context/durability.md`):
//! how good an item is now compared with perfect, as a `Condition` with a
//! ceiling. Wear (direct damage) lowers the condition and can be repaired up
//! to the ceiling; decay (time) lowers both and is never undone.
//!
//! PR 1 of 7 is the core: the condition on every item, the rules by kind
//! (`rules`), the effectiveness curve, stacks averaging, and value. PR 2 is
//! decay: its clock (`clock.rs`), what slows or stops it (`preserve.rs`,
//! salting in `salt.rs`), spoiling (`spoiled.rs`), and what it does to food
//! and materials (`fresh.rs`). PR 3 is combat wear: when two things meet
//! (`wear.rs`, `shield_wear.rs`), wearing an item down (`worn_down.rs`).

mod clock;
mod combat_wear;
mod condition;
mod effect;
mod fresh;
mod hardness;
mod preserve;
mod rules;
mod salt;
mod shield_wear;
mod spoil;
mod spoiled;
mod wear;
mod wears;
mod worn_down;

pub use clock::{Decay, Decayed};
pub use combat_wear::Striking;
pub use condition::{Condition, FULL};
pub use effect::effectiveness;
pub use fresh::{as_material, freshen, freshened, material_steps};
pub use hardness::{SOFT, hardness, toughness};
pub use preserve::{Life, PRESERVED_TIMES, is_hide, lifetime, maturing, saltable};
pub use rules::{Rules, WearRule, rules};
pub use salt::{SaltRefused, salt_needed};
pub use shield_wear::{construction_wear, rim_wear, shield_wear};
pub use spoil::{DecayRule, Spoils, decay_rule};
pub use spoiled::{SpoiledForm, spoil};
pub use wear::{
    ARMOUR_WEAR_PER_HEALTH, BLOW_WEAR, SHIELD_WEAR_PER_HEALTH, armour_wear, blow_wear, met_wear,
};
pub use wears::{Wears, wears};
pub use worn_down::LOOT_LEAST;

#[cfg(test)]
mod wear_tests;

#[cfg(test)]
mod decay_tests;
#[cfg(test)]
mod tests;
