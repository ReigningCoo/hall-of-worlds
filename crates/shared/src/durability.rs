//! Durability (durability plan, owner 2026-12-03; `docs/context/durability.md`):
//! how good an item is now compared with perfect, as a `Condition` with a
//! ceiling. Wear (direct damage) lowers the condition and can be repaired up
//! to the ceiling; decay (time) lowers both and is never undone.
//!
//! PR 1 of 7 is the core: the condition on every item, the rules by kind
//! (`rules`), the effectiveness curve, stacks averaging, and value. PR 2 is
//! decay: its clock (`clock.rs`), what slows or stops it (`preserve.rs`,
//! salting in `salt.rs`), spoiling (`spoiled.rs`), and what it does to food
//! and materials (`fresh.rs`).

mod clock;
mod condition;
mod effect;
mod fresh;
mod hardness;
mod preserve;
mod rules;
mod salt;
mod spoil;
mod spoiled;
mod wears;

pub use clock::{Decay, Decayed};
pub use condition::{Condition, FULL};
pub use effect::effectiveness;
pub use fresh::{as_material, freshen, freshened, material_steps};
pub use hardness::{SOFT, hardness, toughness};
pub use preserve::{Life, PRESERVED_TIMES, is_hide, lifetime, maturing, saltable};
pub use rules::{Rules, WearRule, rules};
pub use salt::{SaltRefused, salt_needed};
pub use spoil::{DecayRule, Spoils, decay_rule};
pub use spoiled::{SpoiledForm, spoil};
pub use wears::{Wears, wears};

#[cfg(test)]
mod decay_tests;
#[cfg(test)]
mod tests;
