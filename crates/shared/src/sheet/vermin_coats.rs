//! Giant vermin's colours (Bestiary plan PR 12): a giant beetle's shell and a
//! giant centipede's plates, as the creature research's colours. Saved by
//! place, so new ones go at the end.

use super::looks::{Choice, colour};
use crate::creature::CreatureKind;

/// A giant beetle's or centipede's colours, or `None` for another kind.
pub(super) fn vermin_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        GiantBeetle => BEETLE_SHELL,
        GiantCentipede => CENTIPEDE_PLATES,
        _ => return None,
    })
}

/// Glossy black, a stag beetle's chestnut, or a jewel beetle's green.
const BEETLE_SHELL: &[Choice] = &[
    colour("Black", [30, 28, 32]),
    colour("Chestnut", [104, 52, 30]),
    colour("Green", [40, 96, 62]),
];

/// Red-brown, a tiger centipede's orange, or blue-black.
const CENTIPEDE_PLATES: &[Choice] = &[
    colour("Red-brown", [122, 48, 30]),
    colour("Orange", [196, 110, 36]),
    colour("Blue-black", [36, 40, 58]),
];
