//! Giant ants (mob combat abilities plan PR 12): about a big dog's size, living
//! underground in hives by breed and caste (`shared::behaviour`'s `Breed` and
//! `Caste`). This is a worker's body; a caste changes its size and attributes
//! (`Caste::size`, `Caste::attributes`) and its looks (`Trait::Caste`). Its
//! body's looks are `shared::body::BEASTS`. First guesses.

use super::bodies::{SKIN, part};
use super::guesses::medians;
use super::{BodyPart, CreatureDef, Location, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// A head, a body and six legs, wearing nothing.
const ANT_BODY: [BodyPart; 3] = [
    part(Location::Head, SKIN),
    part(Location::Torso, SKIN),
    part(Location::Legs, SKIN),
];

/// Strong for its size, tough in its chitin, quick on six legs, simple-minded.
pub(super) const GIANT_ANT: CreatureDef = CreatureDef {
    name: "Giant Ant",
    weight: 40_000,
    size: Size::Small,
    inventory: (1, 1),
    body: &ANT_BODY,
    speed: 120,
    uses_stairs: false,
    playable: false,
    attributes: medians(120, 110, 130, 15),
    bonus_set: &[],
    skills: &[
        ("athletics/climbing", level_practice(4)),
        ("athletics/running", level_practice(2)),
    ],
    abilities: &[Ability::NightVision],
    looks: &[Trait::CoatColour, Trait::Caste],
};
