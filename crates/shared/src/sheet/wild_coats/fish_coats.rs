//! Fish, eels' and sharks' colours and markings (Bestiary plan PR 20): a
//! fish's coat is its scales' or skin's colour, mostly paler underneath as
//! fish are. Saved by place, so new ones go at the end.

use super::super::looks::{Choice, colour};
use super::super::markings::{DARK, Face, Marks, marked, marks};
use crate::creature::CreatureKind;

/// A fish's, an eel's or a shark's colours, or `None` for another kind.
pub(super) fn fish_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        Fish => FISH_COAT,
        Eel => EEL_COAT,
        Shark => SHARK_COAT,
        _ => return None,
    })
}

/// Its markings, for one of these kinds.
pub(super) fn fish_markings(kind: CreatureKind) -> &'static [Choice] {
    use CreatureKind::*;
    match kind {
        Fish => FISH_MARKS,
        Eel => EEL_MARKS,
        Shark => SHARK_MARKS,
        _ => &[],
    }
}

/// Silver, a carp's bronze, blue-grey and olive.
const FISH_COAT: &[Choice] = &[
    colour("Silver", [178, 184, 190]),
    colour("Bronze", [150, 118, 62]),
    colour("Blue-grey", [92, 112, 132]),
    colour("Olive", [104, 112, 70]),
];

/// Olive-brown to a moray's mottled yellow-green.
const EEL_COAT: &[Choice] = &[
    colour("Olive-brown", [88, 80, 50]),
    colour("Dark brown", [58, 46, 34]),
    colour("Yellow-green", [130, 132, 60]),
];

/// Grey, blue-grey and a sandy brown-grey.
const SHARK_COAT: &[Choice] = &[
    colour("Grey", [112, 118, 122]),
    colour("Blue-grey", [84, 102, 122]),
    colour("Brown-grey", [118, 108, 92]),
];

/// A silvery white underneath.
const BELLY: [u8; 3] = [222, 224, 226];

/// Fish: a pale belly, dark bars across the flanks, or a trout's spots.
const FISH_MARKS: &[Choice] = &[
    marked("Pale belly", marks(BELLY, true, Face::Bare)),
    marked(
        "Dark bars",
        Marks {
            stripes: true,
            ..marks(DARK, false, Face::Bare)
        },
    ),
    marked(
        "Spotted",
        Marks {
            spots: true,
            ..marks(DARK, false, Face::Bare)
        },
    ),
];

/// Eels: a yellowish belly, or a moray's dark mottling.
const EEL_MARKS: &[Choice] = &[
    marked("Pale belly", marks([196, 186, 120], true, Face::Bare)),
    marked(
        "Mottled",
        Marks {
            spots: true,
            ..marks(DARK, false, Face::Bare)
        },
    ),
];

/// Sharks: a white belly, or a tiger shark's dark bars.
const SHARK_MARKS: &[Choice] = &[
    marked("White belly", marks(BELLY, true, Face::Bare)),
    marked(
        "Barred",
        Marks {
            stripes: true,
            ..marks(DARK, false, Face::Bare)
        },
    ),
];
