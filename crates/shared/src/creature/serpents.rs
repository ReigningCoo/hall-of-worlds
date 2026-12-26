//! Snakes (Bestiary plan PR 13): a venomous viper (`creature/venom.rs`) and a
//! python that bites to grip and then squeezes in its coils (`constrict.rs`).
//! Both lie along the ground with no limbs (`body::Parts::slither`); their
//! bodies' looks are `shared::body::BEASTS`. Attributes, skills and weights are
//! first guesses, as the other wild animals' are.

use super::bodies::{SKIN, part};
use super::guesses::medians;
use super::{BodyPart, CreatureDef, Location, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// A head and a long body with its tail, wearing nothing: a wyrm's too.
pub(super) const SERPENT_BODY: [BodyPart; 3] = [
    part(Location::Head, SKIN),
    part(Location::Torso, SKIN),
    part(Location::Tail, SKIN),
];

/// A viper (about 1.6 m and 8 kg): slow to move, quick to strike, lying still
/// until something comes too near.
pub(super) const VIPER: CreatureDef = CreatureDef {
    name: "Viper",
    weight: 8_000,
    size: Size::Small,
    inventory: (1, 1),
    body: &SERPENT_BODY,
    speed: 70,
    uses_stairs: false,
    playable: false,
    attributes: medians(60, 160, 80, 10),
    bonus_set: &[],
    skills: &[
        ("stealth/sneaking", level_practice(6)),
        ("athletics/swimming", level_practice(2)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A python (about 5 m and 90 kg): a patient ambusher, gripping with its
/// teeth and throwing its coils round what it catches.
pub(super) const PYTHON: CreatureDef = CreatureDef {
    name: "Python",
    weight: 90_000,
    size: Size::Medium,
    inventory: (2, 2),
    body: &SERPENT_BODY,
    speed: 80,
    uses_stairs: false,
    playable: false,
    attributes: medians(190, 90, 160, 10),
    bonus_set: &[],
    skills: &[
        ("stealth/sneaking", level_practice(5)),
        ("athletics/climbing", level_practice(4)),
        ("athletics/swimming", level_practice(5)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Markings],
};
