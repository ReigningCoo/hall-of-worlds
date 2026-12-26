//! Dragons (dragons plan), from the creature research
//! (`docs/context/research-creatures.md`, "Dragon"). The drake first: later
//! kinds go beside it. Attributes, skills and weights are first guesses.

use super::bodies::HORSE;
use super::guesses::medians;
use super::{CreatureDef, Size};
use crate::sheet::Trait;
use crate::skill::level_practice;

/// A drake (about 1.2 m at the shoulder, 4 m long and 500 kg): a wingless
/// dragon, no flier and no thinker, but as strong as an ox and as quick as a
/// horse over a short run.
pub(super) const DRAKE: CreatureDef = CreatureDef {
    name: "Drake",
    weight: 500_000,
    size: Size::Large,
    inventory: (3, 3),
    body: &HORSE,
    speed: 130,
    uses_stairs: false,
    playable: false,
    attributes: medians(230, 100, 230, 30),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("athletics/climbing", level_practice(3)),
        ("athletics/swimming", level_practice(2)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};
