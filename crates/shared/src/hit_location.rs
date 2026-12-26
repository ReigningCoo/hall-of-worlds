//! Where on a body a blow can land (weapon damage and armour plan PR 3, owner
//! 2026-11-29): every body's places from its layout (`shared::body`: people,
//! beasts, birds and taurs, left and right limbs apart), each with how high it
//! is, how big, which way it looks out, what harm there is worth and the armour
//! location over it; and which of them an attacker can reach by height, range
//! and facing, and which only by stretching out of its natural zone. Pure
//! rules: the server's hits choose among them from PR 4. See
//! `docs/context/shared/hit_location.md` and `docs/context/design/combat.md`.

mod along;
mod body_parts;
mod coils;
mod head;
mod limbs;
mod mass;
mod orb;
mod part;
mod reach;
mod sector;
mod striker;
mod trunk;
mod wings;

pub use along::{Along, WHOLE_LIMB};
pub use body_parts::{hit_parts, hit_parts_in, parts_of};
pub use part::{Facing, HitPart, PartKind};
pub use reach::{Approach, EDGE_UNITS, LUNGE_MM, LUNGE_UNITS, Reached, reachable, size_shares};
pub use sector::Sector;
pub use striker::Striker;

#[cfg(test)]
mod tests;
