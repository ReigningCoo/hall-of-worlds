//! A wild herd's young, and animals that live as a pair with theirs: mute
//! swans, a pen and a cob, sometimes with their cygnets. Two swans alone mind
//! their own business; with cygnets they guard them (the placed band
//! `"family"`, Territorial), while the cygnets keep away from anyone
//! (`"cygnets"`, Timid).

use super::herd::Age;
use crate::behaviour::Band;
use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::rng::Seed;

/// The most young with a herd.
pub(super) const MOST_YOUNG: u64 = 2;

/// A swans' brood, fewest and most.
const BROOD: (u64, u64) = (2, 5);

/// Whether this kind lives as a female and a male together.
pub(super) fn pairs(kind: CreatureKind) -> bool {
    kind == CreatureKind::MuteSwan
}

/// How many young a herd that has any has with it.
pub(super) fn young_with(kind: CreatureKind, rolled: u64) -> u64 {
    match pairs(kind) {
        true => BROOD.0 + rolled % (BROOD.1 - BROOD.0 + 1),
        false => 1 + rolled % MOST_YOUNG,
    }
}

/// The gender of a pair's member: the female first, then the male, then their
/// young, either.
pub(super) fn of_pair(index: i64, rolled: u64) -> Gender {
    let either = [Gender::Male, Gender::Female][(rolled % 2) as usize];
    match index {
        0 => Gender::Female,
        1 => Gender::Male,
        _ => either,
    }
}

/// A member's band: the herd's own, but parents with young with them, and the
/// young, in bands of their own.
pub(super) fn band(kind: CreatureKind, herd: Band, age: Age, rolled: u64) -> Band {
    if !pairs(kind) {
        return herd;
    }
    match age {
        Age::Any | Age::Keeper => herd,
        Age::Grown => Band::placed(Seed::new(rolled), "family"),
        Age::Young => Band::placed(Seed::new(rolled), "cygnets"),
    }
}

#[cfg(test)]
#[path = "family_tests.rs"]
mod tests;
