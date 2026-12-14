//! Giant spiders and giant scorpions (Bestiary plan PR 11): eight-legged
//! hunters about a big dog's size, with no person on top, venomous (the
//! spider's bite, the scorpion's sting: `creature/venom.rs`). Their bodies'
//! looks are `shared::body::BEASTS`. Attributes, skills and weights are first
//! guesses.

use super::bodies::{SKIN, part};
use super::guesses::medians;
use super::{BodyPart, CreatureDef, Location, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// A head, a body and eight legs, wearing nothing.
const ARACHNID_BODY: [BodyPart; 3] = [
    part(Location::Head, SKIN),
    part(Location::Torso, SKIN),
    part(Location::Legs, SKIN),
];

/// Quick and stealthy, a climber that waits for its prey.
pub(super) const GIANT_SPIDER: CreatureDef = CreatureDef {
    name: "Giant Spider",
    weight: 60_000,
    size: Size::Medium,
    inventory: (1, 1),
    body: &ARACHNID_BODY,
    speed: 130,
    uses_stairs: false,
    playable: false,
    attributes: medians(100, 140, 100, 20),
    bonus_set: &[],
    skills: &[
        ("athletics/climbing", level_practice(6)),
        ("stealth/sneaking", level_practice(5)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour],
};

/// Strong in its pincers and hard in its armour, slower than the spider.
pub(super) const GIANT_SCORPION: CreatureDef = CreatureDef {
    name: "Giant Scorpion",
    weight: 70_000,
    size: Size::Medium,
    inventory: (1, 1),
    body: &ARACHNID_BODY,
    speed: 110,
    uses_stairs: false,
    playable: false,
    attributes: medians(130, 100, 140, 15),
    bonus_set: &[],
    skills: &[
        ("athletics/climbing", level_practice(2)),
        ("stealth/sneaking", level_practice(2)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour],
};
