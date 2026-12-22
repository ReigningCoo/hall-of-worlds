//! The plains' grazers' and scavengers' coats and markings (Bestiary plan PR
//! 8), from the creature research's colours: antelope, bison, elk, wild dogs,
//! jackals and spotted hyenas; and the young coats of bison calves and hyena
//! cubs (`plains_young_coat`). Saved by place, so new ones go at the end.

use super::looks::{Choice, colour, word};
use super::markings::{CREAM, Face, Marks, WHITE, marked, marks, patched};
use crate::creature::CreatureKind;

/// A plains kind's coats, or `None` for a kind that isn't one.
pub(super) fn plains_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        Antelope => ANTELOPE_COAT,
        Bison => BISON_COAT,
        Elk => ELK_COAT,
        WildDog => WILD_DOG_COAT,
        Jackal => JACKAL_COAT,
        Hyena => HYENA_COAT,
        _ => return None,
    })
}

/// Its markings, for one of these kinds (`markings_choices`).
pub(super) fn plains_markings(kind: CreatureKind) -> &'static [Choice] {
    use CreatureKind::*;
    match kind {
        Antelope => ANTELOPE_MARKS,
        Bison => BISON_MARKS,
        Elk => ELK_MARKS,
        WildDog => WILD_DOG_MARKS,
        Jackal => JACKAL_MARKS,
        Hyena => HYENA_MARKS,
        _ => &[],
    }
}

/// Tawny to sandy.
const ANTELOPE_COAT: &[Choice] = &[
    colour("Tawny", [182, 132, 80]),
    colour("Red-brown", [150, 92, 56]),
    colour("Sandy", [198, 160, 110]),
];

/// Dark brown to nearly black.
const BISON_COAT: &[Choice] = &[
    colour("Dark brown", [90, 60, 36]),
    colour("Golden brown", [124, 84, 46]),
    colour("Black-brown", [46, 34, 28]),
];

/// Light brown to tan.
const ELK_COAT: &[Choice] = &[
    colour("Light brown", [150, 112, 76]),
    colour("Brown", [122, 86, 56]),
    colour("Tan", [170, 134, 96]),
];

/// Ginger, tan or dark.
const WILD_DOG_COAT: &[Choice] = &[
    colour("Ginger", [190, 124, 64]),
    colour("Tan", [176, 140, 96]),
    colour("Black and tan", [70, 56, 44]),
];

/// Golden to grey-gold.
const JACKAL_COAT: &[Choice] = &[
    colour("Golden", [192, 150, 92]),
    colour("Tan", [170, 130, 84]),
    colour("Grey-gold", [160, 142, 112]),
];

/// Sandy to grey-tan.
const HYENA_COAT: &[Choice] = &[
    colour("Sandy", [188, 160, 116]),
    colour("Tawny", [170, 134, 90]),
    colour("Grey-tan", [156, 142, 118]),
];

/// Antelope: a white belly, and often a white face.
const ANTELOPE_MARKS: &[Choice] = &[
    marked("White belly", marks(WHITE, true, Face::Bare)),
    marked("White belly and blaze", marks(WHITE, true, Face::Blaze)),
];

/// Bison: a dark, woolly head, breast and front legs, the hump behind them paler.
const BISON_MARKS: &[Choice] = &[marked(
    "Dark front",
    Marks {
        hood: true,
        hackles: true,
        ..marks([42, 28, 22], false, Face::Whole)
    },
)];

/// Elk: a dark head and neck, or plain.
const ELK_MARKS: &[Choice] = &[
    marked(
        "Dark neck",
        Marks {
            hood: true,
            ..marks([72, 50, 36], false, Face::Bare)
        },
    ),
    word("Plain"),
];

/// Wild dogs: white points, or blotched dark.
const WILD_DOG_MARKS: &[Choice] = &[
    marked("White points", marks(WHITE, true, Face::Mask)),
    patched("Blotched", [40, 34, 30], 23),
];

/// Jackals: a pale belly, or a dark saddle along the back.
const JACKAL_MARKS: &[Choice] = &[
    marked("Pale belly", marks(CREAM, true, Face::Mask)),
    marked(
        "Dark saddle",
        Marks {
            eel: true,
            ..marks([68, 62, 58], false, Face::Bare)
        },
    ),
];

/// Spotted hyenas: dark spots and a dark muzzle.
const HYENA_MARKS: &[Choice] = &[marked(
    "Dark spots",
    Marks {
        spots: true,
        ..marks([58, 44, 36], false, Face::Mask)
    },
)];

/// A bison calf's coat: a plain red-brown; a hyena cub's: nearly black.
pub(super) fn plains_young_coat(kind: CreatureKind) -> Option<([u8; 3], Marks)> {
    match kind {
        CreatureKind::Bison => Some(([162, 98, 54], marks([162, 98, 54], false, Face::Bare))),
        CreatureKind::Hyena => Some(([54, 46, 42], marks([54, 46, 42], false, Face::Bare))),
        _ => None,
    }
}

#[cfg(test)]
#[path = "plains_coats_tests.rs"]
mod tests;
