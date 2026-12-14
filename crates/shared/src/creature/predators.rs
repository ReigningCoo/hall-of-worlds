//! Predators (Bestiary plan PR 7): bears, lynx, lions, tigers and leopards,
//! from the creature research (`docs/context/research-creatures.md`).
//! Attributes, skills and weights are first guesses, as the woodland game's
//! are.

use super::bodies::HORSE;
use super::guesses::medians;
use super::{CreatureDef, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// A brown bear (sows about 150 kg, boars 300): huge and strong, eating
/// almost anything, keeping to itself and its own ground.
pub(super) const BEAR: CreatureDef = CreatureDef {
    name: "Bear",
    weight: 220_000,
    size: Size::Large,
    inventory: (3, 3),
    body: &HORSE,
    speed: 120,
    uses_stairs: false,
    playable: false,
    attributes: medians(190, 80, 180, 40),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(2)),
        ("athletics/climbing", level_practice(3)),
        ("athletics/swimming", level_practice(3)),
    ],
    abilities: &[Ability::Trample],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A lynx (about 20 kg): a tufted-eared wildcat of northern forests, hunting
/// hares and young deer by night and shy of people.
pub(super) const LYNX: CreatureDef = CreatureDef {
    name: "Lynx",
    weight: 20_000,
    size: Size::Small,
    inventory: (2, 2),
    body: &HORSE,
    speed: 140,
    uses_stairs: false,
    playable: false,
    attributes: medians(50, 150, 50, 40),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(3)),
        ("athletics/climbing", level_practice(4)),
        ("stealth/sneaking", level_practice(5)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A lion (lionesses about 130 kg, lions 190): the great maned cat of the
/// plains, hunting in prides.
pub(super) const LION: CreatureDef = CreatureDef {
    name: "Lion",
    weight: 160_000,
    size: Size::Large,
    inventory: (3, 2),
    body: &HORSE,
    speed: 150,
    uses_stairs: false,
    playable: false,
    attributes: medians(170, 130, 140, 40),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("stealth/sneaking", level_practice(3)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A tiger (tigresses about 130 kg, tigers 200): the great striped cat of
/// jungles and forests, alone, swimming readily.
pub(super) const TIGER: CreatureDef = CreatureDef {
    name: "Tiger",
    weight: 170_000,
    size: Size::Large,
    inventory: (3, 2),
    body: &HORSE,
    speed: 150,
    uses_stairs: false,
    playable: false,
    attributes: medians(180, 130, 140, 40),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("stealth/sneaking", level_practice(5)),
        ("athletics/swimming", level_practice(3)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A leopard (about 55 kg): a spotted climbing cat, alone and unseen until
/// it springs; a black one is a panther.
pub(super) const LEOPARD: CreatureDef = CreatureDef {
    name: "Leopard",
    weight: 55_000,
    size: Size::Medium,
    inventory: (2, 2),
    body: &HORSE,
    speed: 150,
    uses_stairs: false,
    playable: false,
    attributes: medians(110, 150, 90, 40),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("athletics/climbing", level_practice(5)),
        ("stealth/sneaking", level_practice(5)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};
