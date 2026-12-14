//! The open plains' grazers and scavengers (Bestiary plan PR 8): antelope,
//! bison, elk, wild dogs, jackals and hyenas, from the creature research
//! (`docs/context/research-creatures.md`). Attributes, skills and weights are
//! first guesses, as the woodland game's are.

use super::bodies::HORSE;
use super::guesses::medians;
use super::{CreatureDef, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// An antelope (a gazelle to a hartebeest, about 60 kg): swift and keen-eyed,
/// grazing in herds and bounding away from anything that comes near.
pub(super) const ANTELOPE: CreatureDef = CreatureDef {
    name: "Antelope",
    weight: 60_000,
    size: Size::Medium,
    inventory: (2, 2),
    body: &HORSE,
    speed: 160,
    uses_stairs: false,
    playable: false,
    attributes: medians(80, 150, 90, 25),
    bonus_set: &[],
    skills: &[("athletics/running", level_practice(5))],
    abilities: &[Ability::Kick],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A bison (cows about 450 kg, bulls 800): a massive humped ox of the plains,
/// grazing in herds, slow to anger and terrible once roused.
pub(super) const BISON: CreatureDef = CreatureDef {
    name: "Bison",
    weight: 650_000,
    size: Size::Large,
    inventory: (3, 3),
    body: &HORSE,
    speed: 120,
    uses_stairs: false,
    playable: false,
    attributes: medians(220, 70, 200, 20),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(3)),
        ("athletics/swimming", level_practice(2)),
    ],
    abilities: &[Ability::Trample],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// An elk (cows about 230 kg, bulls 320): the great antlered deer of
/// northern woods and meadows, wary and a strong swimmer.
pub(super) const ELK: CreatureDef = CreatureDef {
    name: "Elk",
    weight: 280_000,
    size: Size::Large,
    inventory: (3, 3),
    body: &HORSE,
    speed: 150,
    uses_stairs: false,
    playable: false,
    attributes: medians(150, 120, 150, 25),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("athletics/swimming", level_practice(3)),
    ],
    abilities: &[Ability::Kick],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A wild dog (about 25 kg): lean and long-legged, running down its prey in
/// packs by day.
pub(super) const WILD_DOG: CreatureDef = CreatureDef {
    name: "Wild dog",
    weight: 25_000,
    size: Size::Small,
    inventory: (2, 2),
    body: &HORSE,
    speed: 150,
    uses_stairs: false,
    playable: false,
    attributes: medians(70, 150, 80, 40),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(5)),
        ("stealth/sneaking", level_practice(2)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A jackal (about 10 kg): a small wild dog of dry lands, out by night in
/// pairs, taking small game and whatever others leave.
pub(super) const JACKAL: CreatureDef = CreatureDef {
    name: "Jackal",
    weight: 10_000,
    size: Size::Small,
    inventory: (2, 1),
    body: &HORSE,
    speed: 140,
    uses_stairs: false,
    playable: false,
    attributes: medians(45, 140, 60, 40),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("stealth/sneaking", level_practice(4)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A spotted hyena (about 60 kg, the females the bigger): strong-jawed and
/// sloping-backed, hunting and scavenging in clans by night, cracking bones.
pub(super) const HYENA: CreatureDef = CreatureDef {
    name: "Hyena",
    weight: 60_000,
    size: Size::Medium,
    inventory: (2, 2),
    body: &HORSE,
    speed: 130,
    uses_stairs: false,
    playable: false,
    attributes: medians(130, 110, 140, 45),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("stealth/sneaking", level_practice(2)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};
