use shared::item::ItemKind;

use super::build;
use crate::item_art::ranged::fit::{fitted, inside};

/// Every tool drawn here stays inside its picture with room for its edge.
#[test]
fn every_leatherworking_tool_stays_inside_its_picture() {
    let kinds = [
        ItemKind::RoundKnife,
        ItemKind::Awl,
        ItemKind::Last,
        ItemKind::Stamps,
    ];
    for kind in kinds {
        let (model, fit, cells) = build(kind);
        let placed = fitted(&model, cells, fit);
        assert!(!placed.is_empty(), "{kind:?}");
        assert!(inside(&placed, cells), "{kind:?} past its picture");
    }
}
