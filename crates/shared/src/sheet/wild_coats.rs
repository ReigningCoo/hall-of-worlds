//! Woodland game's coats and markings (Bestiary plan PR 6), from the creature
//! research's colours: red deer, wild boar, red foxes and hares; and their
//! young's own coats, a fawn's spots and a wild piglet's pale lines
//! (`young_coat`). Saved by place, so new ones go at the end.

use super::looks::{Choice, colour, word};
use super::markings::{CREAM, Face, Marks, WHITE, marked, marks};
use crate::creature::CreatureKind;

mod fish_coats;
mod jelly_coats;
mod orb_coats;
mod wild_bird_looks;

pub(super) use wild_bird_looks::{wild_bird_markings, wild_feathers};

/// A wild kind's coats, or `None` for a kind that isn't one of these.
pub(super) fn wild_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        Deer => DEER_COAT,
        Boar => BOAR_COAT,
        Fox => FOX_COAT,
        Hare => HARE_COAT,
        _ => {
            return super::predator_coats::predator_coat(kind)
                .or_else(|| super::dragon_coats::dragon_coat(kind))
                .or_else(|| super::plains_coats::plains_coat(kind))
                .or_else(|| super::reptile_coats::reptile_coat(kind))
                .or_else(|| super::vermin_coats::vermin_coat(kind))
                .or_else(|| jelly_coats::jelly_coat(kind))
                .or_else(|| orb_coats::orb_coat(kind))
                .or_else(|| wild_bird_looks::bat_coat(kind))
                .or_else(|| fish_coats::fish_coat(kind));
        }
    })
}

/// Whether this kind's coat is its scales' or skin's: a reptile's, a fish's.
pub(super) fn scaled_coat(kind: CreatureKind) -> bool {
    super::reptile_coats::reptile_coat(kind).is_some()
        || fish_coats::fish_coat(kind).is_some()
        || super::dragon_coats::dragon_coat(kind).is_some()
}

/// A reptile's, a dragon's or a fish's markings (`markings_choices`).
pub(super) fn scaled_markings(kind: CreatureKind) -> &'static [Choice] {
    if let Some(markings) = super::dragon_coats::dragon_markings(kind) {
        return markings;
    }
    match fish_coats::fish_coat(kind) {
        Some(_) => fish_coats::fish_markings(kind),
        None => super::reptile_coats::reptile_markings(kind),
    }
}

/// Its markings, for one of these kinds (`markings_choices`).
pub(super) fn wild_markings(kind: CreatureKind) -> &'static [Choice] {
    use CreatureKind::*;
    match kind {
        Deer => DEER_MARKS,
        Boar => BOAR_MARKS,
        Fox => FOX_MARKS,
        Hare => HARE_MARKS,
        _ => &[],
    }
}

/// Red-brown in summer, greyer in winter.
const DEER_COAT: &[Choice] = &[
    colour("Red-brown", [138, 76, 42]),
    colour("Brown", [112, 76, 50]),
    colour("Grey-brown", [118, 100, 82]),
];

/// Bristles dark brown to grey or black.
const BOAR_COAT: &[Choice] = &[
    colour("Dark brown", [72, 54, 42]),
    colour("Grey", [98, 92, 86]),
    colour("Black", [44, 38, 34]),
    colour("Red-brown", [112, 72, 48]),
];

/// Mostly red; a few silver or grey.
const FOX_COAT: &[Choice] = &[
    colour("Red", [192, 94, 40]),
    colour("Pale red", [206, 140, 84]),
    colour("Silver", [74, 70, 72]),
];

/// Brown, greyer, or a mountain hare's winter white.
const HARE_COAT: &[Choice] = &[
    colour("Brown", [150, 112, 74]),
    colour("Grey-brown", [134, 118, 96]),
    colour("White", [236, 234, 228]),
];

/// Deer: mostly a pale rump and belly.
const DEER_MARKS: &[Choice] = &[
    marked("Pale belly", marks(CREAM, true, Face::Bare)),
    word("Plain"),
];

/// Boar: plain, or a paler snout and cheeks.
const BOAR_MARKS: &[Choice] = &[
    word("Plain"),
    marked("Pale cheeks", marks([150, 136, 118], false, Face::Mask)),
];

/// Foxes: a white throat, belly and cheeks.
const FOX_MARKS: &[Choice] = &[
    marked("White chest and cheeks", marks(WHITE, true, Face::Mask)),
    marked("White chest", marks(WHITE, true, Face::Bare)),
];

/// Hares: a pale belly.
const HARE_MARKS: &[Choice] = &[
    marked("Pale belly", marks(CREAM, true, Face::Bare)),
    word("Plain"),
];

/// The coat a young one of this kind has instead of its own, with its
/// markings: a fawn red-brown with white spots, a wild piglet brown with pale
/// lines (others: `predator_coats`, `plains_coats`). `None` for any other kind (its young look as its grown ones do).
pub fn young_coat(kind: CreatureKind) -> Option<([u8; 3], Marks)> {
    match kind {
        CreatureKind::Deer => Some((
            [150, 84, 46],
            Marks {
                spots: true,
                ..marks(WHITE, true, Face::Bare)
            },
        )),
        CreatureKind::Boar => Some((
            [116, 80, 52],
            Marks {
                lines: true,
                ..marks([210, 186, 140], false, Face::Bare)
            },
        )),
        _ => super::predator_coats::predator_young_coat(kind)
            .or_else(|| super::plains_coats::plains_young_coat(kind)),
    }
}

#[cfg(test)]
#[path = "wild_coats_tests.rs"]
mod tests;
