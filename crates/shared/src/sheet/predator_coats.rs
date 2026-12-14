//! Predators' coats and markings (Bestiary plan PR 7), from the creature
//! research's colours: brown bears, lynx, lions, tigers and leopards; and a lion
//! cub's spotted coat (`predator_young_coat`). Saved by place, so new ones go at
//! the end.

use super::looks::{Choice, colour, word};
use super::markings::{CREAM, DARK, Face, Marks, marked, marks};
use crate::creature::CreatureKind;

/// A predator's coats, or `None` for a kind that isn't one.
pub(super) fn predator_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        Bear => BEAR_COAT,
        Lynx => LYNX_COAT,
        Lion => LION_COAT,
        Tiger => TIGER_COAT,
        Leopard => LEOPARD_COAT,
        _ => return None,
    })
}

/// Its markings, for one of these kinds (`markings_choices`).
pub(super) fn predator_markings(kind: CreatureKind) -> &'static [Choice] {
    use CreatureKind::*;
    match kind {
        Bear => BEAR_MARKS,
        Lynx => LYNX_MARKS,
        Lion => LION_MARKS,
        Tiger => TIGER_MARKS,
        Leopard => LEOPARD_MARKS,
        _ => &[],
    }
}

/// Brown, from cinnamon to nearly black, or grizzled grey-brown.
const BEAR_COAT: &[Choice] = &[
    colour("Brown", [96, 64, 40]),
    colour("Dark brown", [62, 44, 32]),
    colour("Grizzled", [122, 100, 76]),
    colour("Cinnamon", [140, 90, 52]),
    colour("Black", [36, 32, 30]),
];

/// Grey to tawny, a little red.
const LYNX_COAT: &[Choice] = &[
    colour("Grey", [150, 140, 124]),
    colour("Tawny", [168, 128, 86]),
    colour("Red-grey", [160, 118, 92]),
];

/// Tawny to gold.
const LION_COAT: &[Choice] = &[
    colour("Tawny", [190, 150, 96]),
    colour("Gold", [204, 164, 96]),
    colour("Pale", [214, 190, 148]),
];

/// Orange; rarely white.
const TIGER_COAT: &[Choice] = &[
    colour("Orange", [214, 120, 46]),
    colour("Deep orange", [190, 96, 36]),
    colour("White", [236, 230, 218]),
];

/// Gold; a black one is a panther.
const LEOPARD_COAT: &[Choice] = &[
    colour("Gold", [204, 160, 84]),
    colour("Pale gold", [214, 184, 122]),
    colour("Black", [30, 28, 28]),
];

/// Bears: plain, or a paler muzzle.
const BEAR_MARKS: &[Choice] = &[
    word("Plain"),
    marked("Pale muzzle", marks([164, 128, 92], false, Face::Mask)),
];

/// Lynx: dark spots over the back, or a pale belly.
const LYNX_MARKS: &[Choice] = &[
    marked(
        "Dark spots",
        Marks {
            spots: true,
            ..marks([62, 50, 42], false, Face::Bare)
        },
    ),
    marked("Pale belly", marks(CREAM, true, Face::Bare)),
];

/// Lions: a pale belly and muzzle.
const LION_MARKS: &[Choice] = &[marked("Pale belly", marks(CREAM, true, Face::Mask))];

/// Tigers: black stripes across the trunk, neck and legs.
const TIGER_MARKS: &[Choice] = &[marked(
    "Black stripes",
    Marks {
        stripes: true,
        ..marks([28, 24, 22], false, Face::Bare)
    },
)];

/// Leopards: black rosettes.
const LEOPARD_MARKS: &[Choice] = &[marked(
    "Rosettes",
    Marks {
        rosettes: true,
        ..marks(DARK, false, Face::Bare)
    },
)];

/// A lion cub's coat: paler and greyer, spotted dark until it is grown.
pub(super) fn predator_young_coat(kind: CreatureKind) -> Option<([u8; 3], Marks)> {
    match kind {
        CreatureKind::Lion => Some((
            [184, 152, 112],
            Marks {
                spots: true,
                ..marks([120, 92, 64], false, Face::Bare)
            },
        )),
        _ => None,
    }
}

#[cfg(test)]
#[path = "predator_coats_tests.rs"]
mod tests;
