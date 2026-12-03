use shared::smithing::Blank;

use super::build;
use crate::item_art::ranged::fit::{fitted, inside};

/// Every blank stays inside its picture, in small and long cells alike.
#[test]
fn every_blank_stays_inside_its_picture() {
    for blank in Blank::ALL {
        let (model, fit) = build(blank);
        for cells in [(1, 1), (1, 5), (2, 2), (3, 2)] {
            let placed = fitted(&model, cells, fit);
            assert!(!placed.is_empty(), "{blank:?}");
            assert!(
                inside(&placed, cells),
                "{blank:?} past its {cells:?} picture"
            );
        }
    }
}
