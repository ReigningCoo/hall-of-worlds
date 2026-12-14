//! Poison coatings (ranged weapons plan PR 8): a poison paste from Alchemy
//! (`shared::alchemy`; harmful doses, from deadly fungi or herbs in the
//! Mortar) spread on what harms by an edge or a point, enough to cover it,
//! within reason (owner, 2026-11-30): one weapon, a sheaf of arrows or bolts,
//! a handful of thrown darts each take one paste. Melee weapons too. A coated
//! thing carries the paste's harmful doses (`Coating`) for a few hits; a hit
//! that cuts or stabs and harms puts them into the wound (`wound`). Some
//! creatures' bites and stings carry a fixed venom the same way (`Venom`).

mod coat;
mod coatable;
mod form;
mod venom;
mod wound;

pub use coat::{CoatRefused, Coated, poison_of};
pub use coatable::{HANDFUL, coatable, harming_split, pieces_a_coating};
pub use form::{AMMO_HITS, Coating, WEAPON_HITS};
pub use venom::Venom;
pub use wound::{DRAIN_SECONDS, Wound, enters, wound};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod venom_tests;
