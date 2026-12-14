//! Reptiles' colours and markings (Bestiary plan PR 9): crocodiles, giant
//! lizards and giant tortoises; snakes (PR 13), vipers and pythons. A reptile's coat is its skin's colour, its
//! scales' or its shell's. Saved by place, so new ones go at the end.

use super::looks::{Choice, colour, word};
use super::markings::{DARK, Face, Marks, marked, marks};
use crate::creature::CreatureKind;

/// A reptile's colours, or `None` for a kind that isn't one.
pub(super) fn reptile_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        Crocodile => CROCODILE_COAT,
        GiantLizard => LIZARD_COAT,
        Tortoise => TORTOISE_COAT,
        Viper => VIPER_COAT,
        Python => PYTHON_COAT,
        _ => return None,
    })
}

/// Its markings, for one of these kinds (`markings_choices`).
pub(super) fn reptile_markings(kind: CreatureKind) -> &'static [Choice] {
    use CreatureKind::*;
    match kind {
        Crocodile => CROCODILE_MARKS,
        GiantLizard => LIZARD_MARKS,
        Tortoise => TORTOISE_MARKS,
        Viper => VIPER_MARKS,
        Python => PYTHON_MARKS,
        _ => &[],
    }
}

/// Olive to grey-brown.
const CROCODILE_COAT: &[Choice] = &[
    colour("Olive", [88, 96, 60]),
    colour("Dark olive", [62, 68, 44]),
    colour("Grey-brown", [96, 88, 70]),
];

/// Grey to dusky brown.
const LIZARD_COAT: &[Choice] = &[
    colour("Grey", [110, 104, 92]),
    colour("Dark grey", [70, 68, 62]),
    colour("Brown", [116, 92, 64]),
];

/// The shell's brown to grey.
const TORTOISE_COAT: &[Choice] = &[
    colour("Brown", [104, 86, 60]),
    colour("Grey", [118, 114, 104]),
    colour("Dark", [60, 56, 48]),
];

/// Sandy to grey-brown, for lying unseen.
const VIPER_COAT: &[Choice] = &[
    colour("Sandy", [168, 146, 104]),
    colour("Grey-brown", [112, 100, 82]),
    colour("Rust", [140, 92, 60]),
];

/// Tan to olive, under its blotches.
const PYTHON_COAT: &[Choice] = &[
    colour("Tan", [150, 124, 80]),
    colour("Olive", [104, 100, 64]),
    colour("Dark brown", [76, 58, 40]),
];

/// A pale, yellowish belly.
const BELLY: [u8; 3] = [200, 190, 150];

/// Crocodiles: a pale belly, or dark bands across the back and tail.
const CROCODILE_MARKS: &[Choice] = &[
    marked("Pale belly", marks(BELLY, true, Face::Bare)),
    marked(
        "Dark bands",
        Marks {
            stripes: true,
            ..marks(DARK, false, Face::Bare)
        },
    ),
];

/// Monitors: pale spots in rows, or dark bands.
const LIZARD_MARKS: &[Choice] = &[
    marked(
        "Pale spots",
        Marks {
            spots: true,
            ..marks([200, 186, 140], false, Face::Bare)
        },
    ),
    marked(
        "Dark bands",
        Marks {
            stripes: true,
            ..marks(DARK, false, Face::Bare)
        },
    ),
];

/// Tortoises: plain, or pale rings on the shell's plates.
const TORTOISE_MARKS: &[Choice] = &[
    word("Plain"),
    marked(
        "Pale plates",
        Marks {
            rosettes: true,
            ..marks([190, 170, 110], false, Face::Bare)
        },
    ),
];

/// Vipers: a dark chain of blotches along the back, or dark bands.
const VIPER_MARKS: &[Choice] = &[
    marked(
        "Dark blotches",
        Marks {
            spots: true,
            ..marks(DARK, true, Face::Bare)
        },
    ),
    marked(
        "Dark bands",
        Marks {
            stripes: true,
            ..marks(DARK, false, Face::Bare)
        },
    ),
];

/// Pythons: dark-edged blotches all over, or a pale belly only.
const PYTHON_MARKS: &[Choice] = &[
    marked(
        "Blotched",
        Marks {
            rosettes: true,
            ..marks(DARK, true, Face::Bare)
        },
    ),
    marked("Pale belly", marks(BELLY, true, Face::Bare)),
];

#[cfg(test)]
#[path = "reptile_coats_tests.rs"]
mod tests;
