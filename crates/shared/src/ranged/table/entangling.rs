//! Bolas, throwing nets and lassos: they catch rather than harm (owner,
//! 2026-11-29). What they do is PR 7's.

use super::super::{Design as D, Family};
use super::{BASE, Cells, Row};
use crate::item::Shape;
use crate::material::Material as M;

const ROPES: &[(M, u64)] = &[
    (M::Hemp, 40),
    (M::Rawhide, 30),
    (M::Haircloth, 15),
    (M::Leather, 15),
];
const COIL: Shape = Shape::rectangle(2, 2);

pub(super) const ENTANGLING: &[Row] = &[
    // Weights on cords that wrap the legs: two or three, now and then more.
    // Its length is the cords', its weight for two weights.
    Row {
        design: D::Bolas,
        family: Family::Bolas,
        weight: 1,
        length: (900, 1500),
        grams: (300, 600),
        mains: &[(M::Bone, 30), (M::Iron, 25), (M::Lead, 25), (M::Oak, 20)],
        seconds: &[
            (M::Rawhide, 40),
            (M::Leather, 30),
            (M::Sinew, 20),
            (M::Hemp, 10),
        ],
        count: (2, 4),
        cells: Cells::Fixed(Shape::rectangle(2, 1)),
        ..BASE
    },
    // Cast underhand, weighted round its edge, a drawrope on the wrist.
    Row {
        design: D::ThrowingNet,
        family: Family::Net,
        weight: 1,
        length: (2000, 3500),
        grams: (1500, 3500),
        mains: &[(M::Hemp, 50), (M::Linen, 30), (M::Cotton, 20)],
        seconds: &[(M::Lead, 70), (M::Iron, 20), (M::Bone, 10)],
        cells: Cells::Fixed(COIL),
        ..BASE
    },
    // A noose, tightened and held or tied off.
    Row {
        design: D::Lasso,
        family: Family::Lasso,
        weight: 4,
        length: (8500, 21000),
        grams: (800, 2000),
        mains: ROPES,
        cells: Cells::Fixed(COIL),
        ..BASE
    },
    // Braided rawhide.
    Row {
        design: D::Reata,
        family: Family::Lasso,
        generic: Some(D::Lasso),
        weight: 1,
        length: (12000, 21000),
        grams: (1200, 2100),
        mains: &[(M::Rawhide, 1)],
        cells: Cells::Fixed(COIL),
        ..BASE
    },
];
