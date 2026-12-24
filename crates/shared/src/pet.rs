//! Pets sold in towns (companions plan PR 7, `docs/context/design/social.md`):
//! a tame animal in a shop's stock as an item (`ItemKind::Pet`, its
//! `PetForm`), which on being bought becomes a companion instead of going
//! into the buyer's inventory (`trade::complete`'s `Completed::pets`). Which
//! animals a town sells, and what each costs.
//!
//! Only kept animals with a creature kind are sold (`shared::livestock`'s
//! `pet`): dogs and cats come when there are kinds for them.

mod choose;
mod form;
mod price;

pub use choose::{animal_for, sold};
pub use form::{PET_GRAMS, PetForm, new_pet};
pub use price::{copper, fine};

#[cfg(test)]
mod tests;
