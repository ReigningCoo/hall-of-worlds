use shared::hall::GateDesign;

use super::*;
use crate::view3d::TOKEN_DIAMETER;

/// Every design, scaled to the gate height, stands within its base as it
/// turns (the base is a token wide).
#[test]
fn every_gate_fits_its_base() {
    for design in GateDesign::ALL {
        let (width, height) = GateModel::size(design);
        let drawn = width * GATE_HEIGHT / height;
        assert!(
            drawn <= TOKEN_DIAMETER,
            "{design:?} is {drawn} wide, its base {TOKEN_DIAMETER}"
        );
    }
}

/// Past the seam, or just short of it, the gates beyond it stand near.
#[test]
fn a_gate_stands_at_the_turn_nearest_the_player() {
    let gate = GateInfo {
        entrance: 0,
        x: 990,
        y: 5,
        place: 0,
    };
    let at = |x| beside(&gate, x, 1000).x;
    assert_eq!(at(900), 990);
    assert_eq!(at(10), -10, "just across the seam");
    assert_eq!(at(-2005), -2010, "two turns on");
    assert_eq!(at(1980), 1990);
}
