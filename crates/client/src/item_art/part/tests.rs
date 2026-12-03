use shared::cask::CaskSize;
use shared::part::{BuckleShape, Fitting, HeadOf};
use shared::ranged::Head;

use super::{Shown, build};
use crate::item_art::ranged::fit::{Fit, fitted, inside};

/// Everything a part's picture can show, each in some cells it may have.
fn every_shown() -> Vec<(Shown, (u8, u8))> {
    let mut shown: Vec<(Shown, (u8, u8))> = Vec::new();
    shown.extend(BuckleShape::ALL.map(|shape| (Shown::Buckle(shape), (1, 1))));
    shown.extend(HeadOf::ALL.map(|head| (Shown::Head(head), (1, 2))));
    shown.extend(HeadOf::ALL.map(|head| (Shown::Head(head), (2, 2))));
    for head in [
        Head::Bodkin,
        Head::Broadhead,
        Head::Barbed,
        Head::Trilobate,
        Head::Blunt,
    ] {
        shown.push((Shown::Arrowheads(head), (1, 1)));
        shown.push((Shown::BoltHeads(head), (1, 1)));
    }
    shown.extend(Fitting::ALL.map(|fitting| (Shown::Fittings(fitting), (1, 2))));
    shown.extend(Fitting::ALL.map(|fitting| (Shown::Fittings(fitting), (1, 1))));
    shown.push((Shown::Rivets, (1, 1)));
    shown.push((Shown::Hoops(CaskSize::Barrel), (3, 3)));
    shown.push((Shown::Prod, (4, 1)));
    shown
}

/// Every part is drawn, inside its picture with room for its edge.
#[test]
fn every_part_stays_inside_its_picture() {
    for (shown, cells) in every_shown() {
        let placed = fitted(&build(shown), cells, Fit::Even);
        assert!(!placed.is_empty(), "{shown:?} draws nothing");
        assert!(inside(&placed, cells), "{shown:?} past its picture");
    }
}
