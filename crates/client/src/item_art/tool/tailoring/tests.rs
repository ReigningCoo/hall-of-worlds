use super::{TAILORING_TOOLS, picture_model};
use crate::item_art::ranged::fit::{Fit, fitted, inside};

/// Every one of Tailoring's tools stays inside its picture with room for
/// its edge.
#[test]
fn every_tailoring_tool_stays_inside_its_picture() {
    for kind in TAILORING_TOOLS {
        let cells = super::super::cells(kind);
        let placed = fitted(&picture_model(kind), cells, Fit::Even);
        assert!(!placed.is_empty(), "{kind:?}");
        assert!(inside(&placed, cells), "{kind:?} past its picture");
    }
}
