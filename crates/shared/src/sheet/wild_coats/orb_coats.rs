//! Floating eyes' hides (Bestiary plan PR 16): the leathery ball round the
//! eye. Saved by place, so new ones go at the end.

use super::super::looks::{Choice, colour};
use crate::creature::CreatureKind;

/// A floating eye's hides, or `None` for another kind.
pub(super) fn orb_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    match kind {
        CreatureKind::FloatingEye => Some(ORB_HIDE),
        _ => None,
    }
}

/// Fleshy and bruised: pale flesh, liver, grey-green and bruise purple.
const ORB_HIDE: &[Choice] = &[
    colour("Pale flesh", [214, 170, 150]),
    colour("Liver", [120, 56, 48]),
    colour("Grey-green", [112, 128, 104]),
    colour("Bruise purple", [104, 72, 112]),
];
