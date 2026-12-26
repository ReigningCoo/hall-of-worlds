//! Dragons (dragons plan), from the creature research
//! (`docs/context/research-creatures.md`, "Dragon"). The drake first: later
//! kinds go beside it. Attributes, skills and weights are first guesses.

use super::bodies::HORSE;
use super::guesses::medians;
use super::serpents::SERPENT_BODY;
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
    attributes: medians(300, 110, 300, 30),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(4)),
        ("athletics/climbing", level_practice(3)),
        ("athletics/swimming", level_practice(2)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A young dragon (about 1.5 m at the shoulder, 6 m long and 1.1 t): a flier on four
/// legs, winged or not (`sheet::DragonForm`), more than twice a drake and with a mind
/// of its own.
pub(super) const DRAGON: CreatureDef = CreatureDef {
    name: "Dragon",
    weight: 1_100_000,
    size: Size::Giant,
    inventory: (6, 4),
    body: &HORSE,
    speed: 130,
    uses_stairs: false,
    playable: false,
    attributes: medians(420, 100, 420, 140),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(3)),
        ("athletics/climbing", level_practice(3)),
        ("athletics/swimming", level_practice(3)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings, Trait::Form],
};

/// A wyvern (about 1.4 m at the shoulder, 5.5 m long and 700 kg): a flier on two legs
/// and its own folded wings, between a drake and a dragon in strength, with an animal's
/// mind.
pub(super) const WYVERN: CreatureDef = CreatureDef {
    name: "Wyvern",
    weight: 700_000,
    size: Size::Huge,
    inventory: (4, 3),
    body: &HORSE,
    speed: 125,
    uses_stairs: false,
    playable: false,
    attributes: medians(290, 120, 260, 35),
    bonus_set: &[],
    skills: &[
        ("athletics/running", level_practice(2)),
        ("athletics/climbing", level_practice(5)),
        ("athletics/swimming", level_practice(1)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};

/// A wyrm (about 10 m long and 2 t): legless, slow on the ground and at home in water,
/// it bites, then throws its coils round what it has caught, as a python does.
pub(super) const WYRM: CreatureDef = CreatureDef {
    name: "Wyrm",
    weight: 2_000_000,
    size: Size::Huge,
    inventory: (4, 3),
    body: &SERPENT_BODY,
    speed: 90,
    uses_stairs: false,
    playable: false,
    attributes: medians(330, 90, 330, 30),
    bonus_set: &[],
    skills: &[
        ("stealth/sneaking", level_practice(2)),
        ("athletics/swimming", level_practice(6)),
    ],
    abilities: &[],
    looks: &[Trait::CoatColour, Trait::Markings],
};
