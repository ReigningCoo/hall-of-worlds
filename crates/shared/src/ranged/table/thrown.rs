//! Slings, darts, throwing clubs and boomerangs: what is thrown or slung by
//! hand. Weights are first guesses where the research had none.

use super::super::{Design as D, Family};
use super::{BASE, Cells, Row};
use crate::item::Shape;
use crate::material::Material as M;

const CORDS: &[(M, u64)] = &[
    (M::Wool, 30),
    (M::Hemp, 25),
    (M::Linen, 20),
    (M::Leather, 15),
    (M::Rawhide, 10),
];
const POUCHES: &[(M, u64)] = &[(M::Leather, 60), (M::Wool, 20), (M::Hemp, 20)];
const HEADS: &[(M, u64)] = &[(M::Iron, 60), (M::Steel, 30), (M::Bronze, 10)];
const SHAFTS: &[(M, u64)] = &[(M::Ash, 40), (M::Hazel, 30), (M::Birch, 30)];
const HARDWOODS: &[(M, u64)] = &[
    (M::Acacia, 25),
    (M::Mopane, 20),
    (M::Hickory, 15),
    (M::Oak, 15),
    (M::Olive, 15),
    (M::Ebony, 10),
];
const ONE: Shape = Shape::rectangle(1, 1);
/// All but its top-right cell: an L.
const BOOMERANG: Shape = Shape::rectangle(2, 2).without(1 << 1);

const DART: Row = Row {
    family: Family::Dart,
    mains: HEADS,
    seconds: SHAFTS,
    cells: Cells::Long {
        wide: 1,
        per_mm: 200,
    },
    ..BASE
};
const CLUB: Row = Row {
    family: Family::Club,
    mains: HARDWOODS,
    ..BASE
};

pub(super) const THROWN: &[Row] = &[
    // Cords on either side of a pouch, swung and let go: one hand, coiled.
    Row {
        design: D::Sling,
        family: Family::Sling,
        weight: 80,
        length: (600, 1000),
        grams: (30, 60),
        mains: CORDS,
        seconds: POUCHES,
        cells: Cells::Fixed(ONE),
        ..BASE
    },
    // A sling on a staff, two-handed, for heavier stones; a club too.
    Row {
        design: D::StaffSling,
        family: Family::Sling,
        weight: 20,
        length: (1200, 2000),
        grams: (500, 900),
        mains: &[(M::Ash, 40), (M::Oak, 25), (M::Hazel, 20), (M::Elm, 15)],
        seconds: &[(M::Hemp, 50), (M::Leather, 50)],
        hands: 2,
        ..BASE
    },
    Row {
        design: D::ThrowingDart,
        weight: 30,
        length: (300, 600),
        grams: (80, 250),
        ..DART
    },
    // A lead weight behind the head; carried five in a shield's hollow.
    Row {
        design: D::Plumbata,
        generic: Some(D::ThrowingDart),
        weight: 15,
        length: (400, 600),
        grams: (200, 300),
        mains: &[(M::Iron, 1)],
        seconds: &[(M::Ash, 1)],
        ..DART
    },
    // Only a name: a scaled shuriken.
    Row {
        design: D::ThrowingStar,
        length: (120, 210),
        grams: (35, 150),
        seconds: &[],
        cells: Cells::Fixed(ONE),
        ..DART
    },
    Row {
        design: D::Shuriken,
        generic: Some(D::ThrowingStar),
        weight: 15,
        length: (120, 210),
        grams: (35, 150),
        mains: &[(M::Steel, 2), (M::Iron, 1)],
        seconds: &[],
        cells: Cells::Fixed(ONE),
        ..DART
    },
    // A ring with an edge, worn on the arm or turban.
    Row {
        design: D::Chakram,
        weight: 8,
        length: (120, 300),
        grams: (200, 400),
        mains: &[(M::Steel, 3), (M::Iron, 2), (M::Brass, 1)],
        seconds: &[],
        cells: Cells::Square { per_mm: 200 },
        ..DART
    },
    // Several blades and a hook: mambele, kpinga.
    Row {
        design: D::ThrowingIron,
        weight: 4,
        length: (450, 600),
        grams: (350, 600),
        mains: &[(M::Iron, 1)],
        seconds: &[],
        cells: Cells::Long {
            wide: 2,
            per_mm: 200,
        },
        ..DART
    },
    // Spins flat; a club too.
    Row {
        design: D::ThrowingStick,
        weight: 30,
        length: (600, 900),
        grams: (300, 600),
        ..CLUB
    },
    // Knobbed: thrown or swung.
    Row {
        design: D::ThrowingClub,
        weight: 15,
        length: (450, 900),
        grams: (300, 700),
        ..CLUB
    },
    // Heavy, curved, and never comes back.
    Row {
        design: D::Kylie,
        generic: Some(D::ThrowingStick),
        weight: 8,
        length: (600, 1000),
        grams: (300, 500),
        mains: &[(M::Acacia, 2), (M::Mopane, 1)],
        ..CLUB
    },
    Row {
        design: D::Knobkerrie,
        generic: Some(D::ThrowingClub),
        weight: 15,
        length: (600, 900),
        grams: (400, 700),
        ..CLUB
    },
    Row {
        design: D::Rungu,
        generic: Some(D::ThrowingClub),
        weight: 8,
        length: (450, 600),
        grams: (300, 500),
        ..CLUB
    },
    // Hardwood that splits shields.
    Row {
        design: D::Waddy,
        generic: Some(D::ThrowingClub),
        weight: 5,
        length: (800, 1000),
        grams: (500, 800),
        ..CLUB
    },
    // Curved iron or wood: at the neck to kill, the legs to stop.
    Row {
        design: D::Valari,
        generic: Some(D::ThrowingStick),
        weight: 3,
        length: (400, 600),
        grams: (300, 500),
        mains: &[(M::Iron, 1), (M::Ebony, 1), (M::Acacia, 1)],
        ..CLUB
    },
    // Comes back to be caught: light, for birds.
    Row {
        design: D::Boomerang,
        family: Family::Boomerang,
        weight: 1,
        length: (250, 400),
        grams: (70, 150),
        mains: &[
            (M::Acacia, 40),
            (M::Mulberry, 20),
            (M::Ash, 20),
            (M::Birch, 20),
        ],
        cells: Cells::Fixed(BOOMERANG),
        ..BASE
    },
];
