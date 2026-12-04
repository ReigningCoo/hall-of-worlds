use super::{JEWELLERY_TOOLS, build};
use crate::item_art::ranged::fit::{Fit, fitted, inside};

/// Every one of Jewellery's tools stays inside its picture with room for its
/// edge.
#[test]
fn every_jewellery_tool_stays_inside_its_picture() {
    for kind in JEWELLERY_TOOLS {
        let cells = super::super::cells(kind);
        let placed = fitted(&build(kind), cells, Fit::Even);
        assert!(!placed.is_empty(), "{kind:?}");
        assert!(inside(&placed, cells), "{kind:?} past its picture");
    }
}
