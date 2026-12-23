//! Swimming (Bestiary plan PR 19, owner 2026-12-13): creatures that live only
//! in the water, and what that changes.
//!
//! - A swimming mob (a fish: `Plan::Fish`, `body::beasts::fish`) lives only in
//!   deep water and the shallows, never leaving them: a level's `Water`,
//!   `MurkyWater` and `Shallows` (`clearance::swims_in`), which is also the
//!   wilderness's sea, its shallows and its rivers. Mud is a wade but not
//!   water enough. It moves by `clearance::Footing::Aquatic` (`mob::kind_footing`),
//!   checked by both sides as every mover is, and never jumps.
//! - Blows between a swimmer and anyone else land only while the other stands
//!   in water too (wading or swimming: `Cell::is_wet`): a player wading next
//!   to one can be bitten, one on the bank can't, nor strike it
//!   (`combat::Body::swimming`, `in_reach`). Shots and spells reach it as anyone.
//! - Players don't swim this way: good swimmers keep `Footing::Swims`.
//!
//! - Mute swans swim on the water (`paddles`): they walk on land and cross deep
//!   water alike (`Footing::Swims`), and blows reach them on it from the bank,
//!   as they are on the surface.
//!
//! Which kinds swim (`swims`): every beast on `Plan::Fish`: the fish, eels
//! and sharks (PR 20).

use crate::body::{Beast, Plan};
use crate::creature::CreatureKind;
use crate::dungeon::Level;
use crate::spot::Spot;

/// Whether this kind lives only in the water: a beast on `Plan::Fish`.
pub fn swims(kind: CreatureKind) -> bool {
    Beast::of(kind).is_some_and(|beast| matches!(beast.plan, Plan::Fish(_)))
}

/// Whether this kind swims on the water's surface as readily as it walks: a
/// mute swan. It starts on the water (`mob::wild_den`).
pub fn paddles(kind: CreatureKind) -> bool {
    kind == CreatureKind::MuteSwan
}

/// Whether someone standing at `at` on `level` is in the water, as far as a
/// swimmer's blows go: wading or swimming (`Cell::is_wet`).
pub fn in_water(level: &Level, at: Spot) -> bool {
    let (x, y) = at.cell();
    level.cell(x, y).is_wet()
}

#[cfg(test)]
mod tests;
