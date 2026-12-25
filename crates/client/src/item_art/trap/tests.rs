use shared::item::ItemKind;

use super::*;
use crate::item_art::ranged::fit::{fitted, inside};

/// Every trap and trigger that can be carried has a picture, inside its cells
/// with room for its black edge.
#[test]
fn every_trap_item_stays_inside_its_picture() {
    let pieces = [ItemKind::Trap, ItemKind::TrapTrigger].map(TrapPiece::of_kind);
    for piece in pieces.into_iter().flatten() {
        let placed = fitted(&build(piece), piece.cells(), Fit::Even);
        assert!(!placed.is_empty(), "{piece:?}");
        let mut corners = placed.iter().flat_map(|(_, t)| t.iter().flatten());
        assert!(corners.all(|c| c.is_finite()), "{piece:?}");
        assert!(inside(&placed, piece.cells()), "{piece:?}");
    }
}
