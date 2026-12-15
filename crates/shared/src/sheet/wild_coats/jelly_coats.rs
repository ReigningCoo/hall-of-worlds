//! Oozes' and slimes' colours (Bestiary plan PR 14): the jelly's own tint,
//! drawn see-through by the client. Saved by place, so new ones go at the end.

use super::super::looks::{Choice, colour};
use crate::creature::CreatureKind;

/// An ooze's or a slime's colours, or `None` for another kind.
pub(super) fn jelly_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        Ooze => OOZE_JELLY,
        Slime => SLIME_JELLY,
        _ => return None,
    })
}

/// Murky and dark: bile green, amber, grey and tar black.
const OOZE_JELLY: &[Choice] = &[
    colour("Bile green", [96, 128, 40]),
    colour("Amber", [176, 112, 30]),
    colour("Grey", [118, 122, 116]),
    colour("Tar black", [34, 30, 36]),
];

/// Bright and clear: green, blue, pink and pale yellow.
const SLIME_JELLY: &[Choice] = &[
    colour("Green", [80, 196, 80]),
    colour("Blue", [70, 140, 220]),
    colour("Pink", [222, 110, 170]),
    colour("Pale yellow", [226, 214, 110]),
];
