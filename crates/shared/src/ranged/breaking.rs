//! Ammunition breaking (ranged weapons plan PR 4, owner: hitting something
//! hard may break it): arrows, bolts and darts break and lead bullets deform
//! by chance, most on walls and armour; clay shatters to nothing on anything
//! hard; stones never break. A broken one is its damaged make
//! (`AmmoForm::damage`), still shot, much worse. Real item health later.
//! Chances per mille, first guesses.

use super::{Ammo, AmmoForm};
use crate::rng::Rng;

/// What a shot stopped on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A creature, through no armour (or armour it missed).
    Flesh,
    /// A creature's armour, which took something off it.
    Armour,
    Wall,
    /// Fallen to the floor, its momentum spent.
    Floor,
}

impl Stop {
    /// Whether it is a hard hit.
    pub const fn is_hard(self) -> bool {
        matches!(self, Self::Armour | Self::Wall)
    }

    /// The chance it breaks what can break, per mille.
    pub const fn break_chance(self) -> u64 {
        match self {
            Self::Wall => 500,
            Self::Armour => 400,
            Self::Flesh => 100,
            Self::Floor => 50,
        }
    }
}

/// What is left of `ammo` after it stopped on `stop`: itself, its damaged
/// make, or nothing (clay shattered). One roll always, so rolls after it are
/// the same whatever it was.
pub fn after_stop(ammo: &AmmoForm, stop: Stop, rng: &mut Rng) -> Option<AmmoForm> {
    let roll = rng.range_u64(0, 1000);
    match ammo.make.ammo {
        Ammo::ClayShot | Ammo::ClayPellet if stop.is_hard() => None,
        Ammo::LeadBullet if !stop.is_hard() => Some(*ammo),
        _ if roll < stop.break_chance() => Some(ammo.damage().unwrap_or(*ammo)),
        _ => Some(*ammo),
    }
}
