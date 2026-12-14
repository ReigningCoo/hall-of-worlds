//! Woodland game (Bestiary plan PR 6): wild deer, boar, foxes and hares, from
//! the creature research (`docs/context/research-creatures.md`). Attributes,
//! skills and weights are first guesses, as the kept animals' are.

use super::bodies::HORSE;
use super::guesses::medians;
use super::{CreatureDef, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// Red deer (hinds about 90 kg, stags 160): shy, quick and watchful, leaping
/// away at the first sound.
pub(super) const DEER: CreatureDef = CreatureDef {
    name: "Deer",
    weight: 120_000,
    size: Size::Medium,
    inventory: (3, 2),
    body: &HORSE,
    speed: 150,
    uses_stairs: false,
    playable: false,
    attributes: medians(100, 130, 110, 25),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("athletics/swimming", level_practice(2)),
    ],
    abilities: &[Ability::Kick],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// Wild boar (sows about 70 kg, boars 100): bristly, tusked and short-sighted,
/// living in sounders, fierce when cornered.
pub(super) const BOAR: CreatureDef = CreatureDef {
    name: "Boar",
    weight: 90_000,
    size: Size::Medium,
    inventory: (3, 2),
    body: &HORSE,
    speed: 120,
    uses_stairs: false,
    playable: false,
    attributes: medians(110, 80, 130, 30),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(2)),
        ("athletics/swimming", level_practice(2)),
    ],
    abilities: &[Ability::Kick, Ability::Trample, Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// Red foxes (about 6 kg): small, sly hunters of rabbits, hares and fowl,
/// abroad at dusk and by night.
pub(super) const FOX: CreatureDef = CreatureDef {
    name: "Fox",
    weight: 6_000,
    size: Size::Small,
    inventory: (2, 2),
    body: &HORSE,
    speed: 140,
    uses_stairs: false,
    playable: false,
    attributes: medians(30, 140, 40, 45),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(3)),
        ("stealth/sneaking", level_practice(4)),
        ("athletics/swimming", level_practice(1)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// Hares (about 4 kg): bigger and leggier than rabbits, living alone in the
/// open and outrunning what they can't hide from.
pub(super) const HARE: CreatureDef = CreatureDef {
    name: "Hare",
    weight: 4_000,
    size: Size::Tiny,
    inventory: (2, 2),
    body: &HORSE,
    speed: 160,
    uses_stairs: false,
    playable: false,
    attributes: medians(12, 160, 20, 15),
    bonus_set: &[],
    skills: &[("athletics/running", level_practice(5))],
    abilities: &[Ability::Kick],
    looks: &[Trait::CoatColour, Trait::Markings],
};
