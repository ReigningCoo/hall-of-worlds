//! Fish, eels and sharks (Bestiary plan PR 20): creatures that live only in
//! the water (`shared::swim`), on the fish body (`body::beasts::fish`). A shoal
//! of fish keeps clear of everyone; an eel bites whoever wades too near its
//! hole; a shark hunts the open sea. Attributes, skills and weights are first
//! guesses, as the other wild animals' are.

use super::bodies::{SKIN, part};
use super::guesses::medians;
use super::{BodyPart, CreatureDef, Location, Size};
use crate::sheet::Trait;
use crate::skill::level_practice;

/// A head, a body and its tail fin, wearing nothing.
const FISH_BODY: [BodyPart; 3] = [
    part(Location::Head, SKIN),
    part(Location::Torso, SKIN),
    part(Location::Tail, SKIN),
];

/// A fish of a shoal (a carp or a sea bass, about 50 cm and 2 kg): quick to
/// dart away from anything bigger than itself.
pub(super) const FISH: CreatureDef = CreatureDef {
    name: "Fish",
    weight: 2_000,
    size: Size::Tiny,
    inventory: (1, 1),
    body: &FISH_BODY,
    speed: 120,
    uses_stairs: false,
    playable: false,
    attributes: medians(20, 150, 30, 5),
    bonus_set: &[],
    skills: &[("athletics/swimming", level_practice(8))],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// An eel (a moray or a conger, about 1.5 m and 10 kg): it lies in a hole or
/// under a bank and bites whatever comes near.
pub(super) const EEL: CreatureDef = CreatureDef {
    name: "Eel",
    weight: 10_000,
    size: Size::Small,
    inventory: (1, 1),
    body: &FISH_BODY,
    speed: 100,
    uses_stairs: false,
    playable: false,
    attributes: medians(80, 130, 90, 5),
    bonus_set: &[],
    skills: &[
        ("athletics/swimming", level_practice(7)),
        ("stealth/sneaking", level_practice(4)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A shark (a reef or a bull shark, about 3 m and 200 kg): it hunts the
/// open sea, smelling blood from far off.
pub(super) const SHARK: CreatureDef = CreatureDef {
    name: "Shark",
    weight: 200_000,
    size: Size::Large,
    inventory: (2, 2),
    body: &FISH_BODY,
    speed: 130,
    uses_stairs: false,
    playable: false,
    attributes: medians(170, 120, 150, 10),
    bonus_set: &[],
    skills: &[("athletics/swimming", level_practice(9))],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};
