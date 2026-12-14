//! Reptiles (Bestiary plan PR 9): crocodiles, giant lizards and giant
//! tortoises, from the creature research (`docs/context/research-creatures.md`).
//! All three sprawl on legs out at their sides (`body::Parts::sprawl`).
//! Attributes, skills and weights are first guesses, as the woodland game's
//! are.

use super::bodies::HORSE;
use super::guesses::medians;
use super::{CreatureDef, Size};
use crate::sheet::Trait;
use crate::skill::level_practice;

/// A crocodile (about 4 m and 400 kg): slow and low on land, it lies still in
/// the shallows until something comes to drink, then lunges.
pub(super) const CROCODILE: CreatureDef = CreatureDef {
    name: "Crocodile",
    weight: 400_000,
    size: Size::Large,
    inventory: (3, 2),
    body: &HORSE,
    speed: 100,
    uses_stairs: false,
    playable: false,
    attributes: medians(200, 70, 200, 20),
    bonus_set: &[],
    skills: &[
        ("athletics/swimming", level_practice(6)),
        ("stealth/sneaking", level_practice(5)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A giant lizard (a monitor, about 2.5 m and 70 kg): long-tailed and
/// strong-jawed, tasting the air for carrion and prey.
pub(super) const GIANT_LIZARD: CreatureDef = CreatureDef {
    name: "Giant Lizard",
    weight: 70_000,
    size: Size::Medium,
    inventory: (2, 2),
    body: &HORSE,
    speed: 130,
    uses_stairs: false,
    playable: false,
    attributes: medians(120, 110, 130, 20),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(2)),
        ("athletics/climbing", level_practice(3)),
        ("athletics/swimming", level_practice(3)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A giant tortoise (about 1.2 m long and 200 kg): a plodding grazer that
/// draws in its head and legs and waits for trouble to pass.
pub(super) const TORTOISE: CreatureDef = CreatureDef {
    name: "Tortoise",
    weight: 200_000,
    size: Size::Medium,
    inventory: (2, 2),
    body: &HORSE,
    speed: 40,
    uses_stairs: false,
    playable: false,
    attributes: medians(140, 30, 220, 20),
    bonus_set: &[],
    skills: &[],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};
