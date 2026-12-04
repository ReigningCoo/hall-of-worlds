use super::{GLASS_POTTERY_TOOLS, fit, picture_model};
use crate::item_art::ranged::fit::{fitted, inside};

/// Every one of Glassblowing's and Pottery's tools stays inside its
/// picture with room for its edge.
#[test]
fn every_glass_and_pottery_tool_stays_inside_its_picture() {
    for kind in GLASS_POTTERY_TOOLS {
        let cells = super::super::cells(kind);
        let placed = fitted(&picture_model(kind), cells, fit(kind));
        assert!(!placed.is_empty(), "{kind:?}");
        assert!(inside(&placed, cells), "{kind:?} past its picture");
    }
}
