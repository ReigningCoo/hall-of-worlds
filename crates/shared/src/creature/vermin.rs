//! Giant beetles and giant centipedes (Bestiary plan PR 12): six-legged and
//! many-legged vermin about a big dog's size, with no person on top. The beetle
//! is slow and armoured, its males horned; the centipede is quick and long, its
//! venom claws biting (`creature/venom.rs`). Their bodies' looks are
//! `shared::body::BEASTS`. Attributes, skills and weights are first guesses.

use super::bodies::{SKIN, part};
use super::guesses::medians;
use super::{BodyPart, CreatureDef, Location, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// A head, a body and its many legs, wearing nothing.
const VERMIN_BODY: [BodyPart; 3] = [
    part(Location::Head, SKIN),
    part(Location::Torso, SKIN),
    part(Location::Legs, SKIN),
];

/// Strong and very tough under its wing cases, slow, simple-minded.
pub(super) const GIANT_BEETLE: CreatureDef = CreatureDef {
    name: "Giant Beetle",
    weight: 50_000,
    size: Size::Small,
    inventory: (1, 1),
    body: &VERMIN_BODY,
    speed: 90,
    uses_stairs: false,
    playable: false,
    attributes: medians(140, 70, 160, 10),
    bonus_set: &[],
    skills: &[("athletics/climbing", level_practice(3))],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour],
};

/// Quick and slippery along the ground, a hunter in the dark.
pub(super) const GIANT_CENTIPEDE: CreatureDef = CreatureDef {
    name: "Giant Centipede",
    weight: 30_000,
    size: Size::Small,
    inventory: (1, 1),
    body: &VERMIN_BODY,
    speed: 140,
    uses_stairs: false,
    playable: false,
    attributes: medians(90, 150, 100, 15),
    bonus_set: &[],
    skills: &[
        ("athletics/climbing", level_practice(5)),
        ("stealth/sneaking", level_practice(4)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour],
};
