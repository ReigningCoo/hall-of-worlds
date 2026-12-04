use shared::jewellery::Blank;

use super::build;
use crate::item_art::ranged::fit::{Fit, fitted, inside};

/// Every jewellery blank stays inside its picture, in small and larger
/// cells alike.
#[test]
fn every_jewel_blank_stays_inside_its_picture() {
    for blank in Blank::ALL {
        let model = build(blank);
        for cells in [(1, 1), (1, 2), (2, 2)] {
            let placed = fitted(&model, cells, Fit::Even);
            assert!(!placed.is_empty(), "{blank:?}");
            assert!(
                inside(&placed, cells),
                "{blank:?} past its {cells:?} picture"
            );
        }
    }
}
