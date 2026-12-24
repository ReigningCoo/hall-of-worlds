//! Wild birds and bats (Bestiary plan PR 18): crows, ravens, eagles, hawks,
//! owls and vultures, mute swans, and bats, from the creature research
//! (`docs/context/research-creatures.md`). All but the
//! swans, which swim on the water (`shared::swim::paddles`), fly
//! (`shared::flight::flies`). Bats are bigger than most real ones (a flying
//! fox's size), so they are worth a fight. Attributes, skills and weights are
//! first guesses, a neutral adult's, as the kept birds' are.

use super::bodies::CHICKEN;
use super::guesses::medians;
use super::{CreatureDef, Size};
use crate::sheet::{Ability, Trait};
use crate::skill::level_practice;

/// A flyer: a bird's body (head, neck, wings, trunk, legs and feet).
#[allow(clippy::too_many_arguments)]
const fn flyer(
    name: &'static str,
    weight: u32,
    size: Size,
    speed: u32,
    attributes: [u16; 4],
    skills: &'static [(&'static str, u32)],
    abilities: &'static [Ability],
    looks: &'static [Trait],
) -> CreatureDef {
    let [strength, agility, toughness, mind] = attributes;
    CreatureDef {
        name,
        weight,
        size,
        inventory: (2, 2),
        body: &CHICKEN,
        speed,
        uses_stairs: false,
        playable: false,
        attributes: medians(strength, agility, toughness, mind),
        bonus_set: &[],
        skills,
        abilities,
        looks,
    }
}

const FEATHERED: &[Trait] = &[Trait::FeatherColour, Trait::Markings];
const DAY: &[Ability] = &[Ability::Flutter];
const NIGHT: &[Ability] = &[Ability::Flutter, Ability::NightVision];

/// Crows (about 500 g): black, bold and clever, in fields and woods.
pub(super) const CROW: CreatureDef = flyer(
    "Crow",
    500,
    Size::Tiny,
    140,
    [10, 110, 20, 60],
    &[("survival/observation", level_practice(3))],
    DAY,
    FEATHERED,
);

/// Ravens (about 1.2 kg): the crow's bigger kin, of cliffs and wild places.
pub(super) const RAVEN: CreatureDef = flyer(
    "Raven",
    1_200,
    Size::Tiny,
    140,
    [16, 110, 26, 70],
    &[("survival/observation", level_practice(4))],
    DAY,
    FEATHERED,
);

/// Eagles (about 5 kg): the great hunters of mountains and open land,
/// striking with their talons.
pub(super) const EAGLE: CreatureDef = flyer(
    "Eagle",
    5_000,
    Size::Small,
    160,
    [45, 130, 40, 40],
    &[("survival/observation", level_practice(6))],
    DAY,
    FEATHERED,
);

/// Hawks (about 1 kg): quick hunters of woods and fields.
pub(super) const HAWK: CreatureDef = flyer(
    "Hawk",
    1_000,
    Size::Tiny,
    160,
    [20, 150, 25, 35],
    &[("survival/observation", level_practice(5))],
    DAY,
    FEATHERED,
);

/// Owls (about 1.5 kg): silent on soft feathers, hunting by night.
pub(super) const OWL: CreatureDef = flyer(
    "Owl",
    1_500,
    Size::Tiny,
    130,
    [20, 130, 25, 40],
    &[
        ("survival/observation", level_practice(5)),
        ("stealth/sneaking", level_practice(5)),
    ],
    NIGHT,
    FEATHERED,
);

/// Vultures (about 8 kg): bald-headed scavengers circling over the dead.
pub(super) const VULTURE: CreatureDef = flyer(
    "Vulture",
    8_000,
    Size::Small,
    120,
    [40, 90, 50, 30],
    &[("survival/observation", level_practice(5))],
    DAY,
    FEATHERED,
);

/// Mute swans (about 11 kg): slow on land, at home on the water, their wings
/// striking hard.
pub(super) const MUTE_SWAN: CreatureDef = flyer(
    "Mute swan",
    11_000,
    Size::Small,
    70,
    [55, 60, 55, 20],
    &[
        ("athletics/swimming", level_practice(10)),
        ("survival/observation", level_practice(3)),
    ],
    DAY,
    &[Trait::FeatherColour],
);

/// Bats (about 1 kg, a flying fox's size): furred, on leather wings, out by
/// night.
pub(super) const BAT: CreatureDef = flyer(
    "Bat",
    1_000,
    Size::Tiny,
    140,
    [12, 140, 18, 30],
    &[("survival/observation", level_practice(5))],
    NIGHT,
    &[Trait::CoatColour],
);
