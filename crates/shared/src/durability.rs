//! Durability (durability plan, owner 2026-12-03; `docs/context/durability.md`):
//! how good an item is now compared with perfect, as a `Condition` with a
//! ceiling. Wear (direct damage) lowers the condition and can be repaired up
//! to the ceiling; decay (time) lowers both and is never undone.
//!
//! PR 1 of 7 is the core: the condition on every item, the rules by kind
//! (`rules`), the effectiveness curve, stacks averaging, and value. Nothing
//! changes an item's condition yet.

mod condition;
mod effect;
mod hardness;
mod rules;
mod spoil;
mod wears;

pub use condition::{Condition, FULL};
pub use effect::effectiveness;
pub use hardness::{SOFT, hardness, toughness};
pub use rules::{Rules, WearRule, rules};
pub use spoil::{DecayRule, Spoils, decay_rule};
pub use wears::{Wears, wears};

#[cfg(test)]
mod tests;
