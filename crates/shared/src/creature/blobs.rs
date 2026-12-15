//! Oozes and slimes (Bestiary plan PR 14): bodies of acid jelly with no head
//! and no limbs, feeling their way by touch. An ooze stands in a tall,
//! slumping column (`body::Plan::Ooze`); a slime spreads in a low puddle
//! (`body::Plan::Puddle`). Their touch is acid, wearing what it meets
//! (`durability::acid`). Attributes, skills and weights are first guesses.

use super::bodies::{SKIN, part};
use super::guesses::medians;
use super::{BodyPart, CreatureDef, Location, Size};
use crate::sheet::Trait;

/// One mass, wearing nothing.
const BLOB_BODY: [BodyPart; 1] = [part(Location::Torso, SKIN)];

/// An ooze (about 1.4 m tall and 150 kg): slow, strong and hard to hurt,
/// with no mind to speak of.
pub(super) const OOZE: CreatureDef = CreatureDef {
    name: "Ooze",
    weight: 150_000,
    size: Size::Medium,
    inventory: (2, 2),
    body: &BLOB_BODY,
    speed: 60,
    uses_stairs: true,
    playable: false,
    attributes: medians(170, 40, 190, 5),
    bonus_set: &[],
    skills: &[],
    abilities: &[],
    looks: &[Trait::CoatColour],
};

/// A slime (about a metre across and 25 kg): a quicker, weaker puddle,
/// sliding along the floor.
pub(super) const SLIME: CreatureDef = CreatureDef {
    name: "Slime",
    weight: 25_000,
    size: Size::Small,
    inventory: (1, 1),
    body: &BLOB_BODY,
    speed: 80,
    uses_stairs: true,
    playable: false,
    attributes: medians(80, 70, 120, 5),
    bonus_set: &[],
    skills: &[],
    abilities: &[],
    looks: &[Trait::CoatColour],
};
