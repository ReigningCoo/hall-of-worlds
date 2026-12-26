//! Flight (Bestiary plan PR 17, owner 2026-12-13): how high a flying mob is,
//! and what that changes.
//!
//! - A flying mob goes over water, lava, holes, mud and fences, but never
//!   through walls, windows or closed doors (`clearance::Footing::Flies`,
//!   checked by both sides as every mover is).
//! - It flies `High` while travelling, comes `Low` to fight (swooping at what
//!   it is after), and lands to rest once it has been still a while over
//!   ground a walker could stand on (`Flight::next`).
//! - Others' blows reach it only while it is low or landed; shots and spells
//!   reach it always (`melee_reaches`, `combat::Body::flying`).
//! - Players never fly: Levitate stays as it is (`clearance::Footing::Floats`).
//!
//! Which kinds fly (`flies`): the pigeon, the one kept bird that really flies,
//! unless it is penned (a dovecote's pigeons stay in their pen, walking: the
//! server's mover). Chickens, ducks, geese and the other kept birds walk (a
//! short flutter isn't worth a flight), and so do birdfolk, as players of
//! their kind do. The wild birds (crow, raven, hawk, eagle, owl, vulture) and
//! the bat (PR 18) always fly, and so do a dragon, with
//! wings or without, and a wyvern, but they walk most of the time (`walker.rs`). A floating eye floats
//! over water, holes and fences as a flyer does (`mob::kind_footing`) but
//! keeps to its one height: always within reach, never landing.

mod walker;
pub use walker::walks_too;

use serde::{Deserialize, Serialize};

use crate::creature::CreatureKind;

/// How high a flying mob is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Flight {
    /// On the ground, resting: as any walker for blows.
    Landed,
    /// Just over the ground, swooping at what it fights: blows reach it.
    Low,
    /// Up out of reach, travelling: only shots and spells reach it.
    High,
}

/// How long a flyer keeps still before it lands to rest, in ticks (3 s at
/// 20 a second). First guess.
pub const LAND_AFTER_TICKS: u64 = 60;

/// Whether this kind flies (and so has a `Flight`): see the module's notes.
pub fn flies(kind: CreatureKind) -> bool {
    use CreatureKind as K;
    matches!(
        kind,
        K::Pigeon
            | K::Crow
            | K::Raven
            | K::Hawk
            | K::Eagle
            | K::Owl
            | K::Vulture
            | K::Bat
            | K::Dragon
            | K::Wyvern
    )
}

/// Whether others' blows reach someone at this height (`None`: not a flyer,
/// standing as anyone does): only low or landed.
pub fn melee_reaches(flight: Option<Flight>) -> bool {
    flight != Some(Flight::High)
}

/// What a flyer does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aloft {
    /// It moved since last asked.
    pub moved: bool,
    /// It has someone in its sights to fight.
    pub fighting: bool,
    /// How long it has been still, in ticks.
    pub still_for: u64,
    /// How long since it took off or landed, in ticks.
    pub since: u64,
    /// A walker could stand where it is (`movement::mob_can_stand`): not over
    /// water, lava, a hole or a fence.
    pub can_land: bool,
}

impl Flight {
    /// Its height next: low while fighting (landed stays landed only while
    /// still); landed once still `LAND_AFTER_TICKS` where it can land; up
    /// again (high) once it moves; otherwise as it was. Never landed where it
    /// can't land.
    pub fn next(self, now: Aloft) -> Flight {
        let rests = !now.moved && now.still_for >= LAND_AFTER_TICKS && now.can_land;
        if rests || (self == Flight::Landed && !now.moved && now.can_land) {
            return Flight::Landed;
        }
        if now.fighting {
            return Flight::Low;
        }
        match (self, now.moved) {
            (_, true) | (Flight::Landed, false) => Flight::High,
            (was, false) => was,
        }
    }
}

#[cfg(test)]
mod tests;
