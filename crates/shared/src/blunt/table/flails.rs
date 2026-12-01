//! Flails and sectional staves: rows of the blunt table.

use super::templates::{HARDWOODS, JOINED, KNOWN, ONE, RARE, TWO, USUAL};
use super::{Family, Head, Hidden, Join, Row, Section};

const FLAIL: Family = Family::Flail;

/// A stick for a head, its girth a stick's.
const STICKS: Row = Row {
    heads: &[Head::Stick],
    girth: (600, 900),
    head_materials: HARDWOODS,
    ..JOINED
};

/// Flails, in the order they are rolled from.
pub(super) const FLAILS: &[Row] = &[
    Row {
        name: "Flail",
        family: FLAIL,
        generic: true,
        weight: USUAL,
        heads: &[Head::Weight, Head::SpikedBall],
        head: (60, 150),
        handle: (200, 700),
        ..JOINED
    },
    Row {
        name: "Great Flail",
        family: FLAIL,
        generic: true,
        weight: KNOWN,
        heads: &[Head::Weight, Head::SpikedBall],
        head: (80, 200),
        handle: (700, 1800),
        hands: TWO,
        ..JOINED
    },
    Row {
        name: "Military Flail",
        family: FLAIL,
        head: (80, 150),
        handle: (1200, 1800),
        girth: (500, 900),
        tails: &[1, 2, 3],
        hands: TWO,
        ..JOINED
    },
    Row {
        name: "Kisten",
        family: FLAIL,
        head: (50, 100),
        handle: (300, 500),
        join: &[Join::Thong, Join::Rope],
        tails: &[1],
        hands: ONE,
        ..JOINED
    },
    Row {
        name: "Nunchaku",
        family: FLAIL,
        head: (280, 320),
        handle: (280, 320),
        sections: &[2],
        join: &[Join::Chain, Join::Rope],
        section: &[Section::Octagonal, Section::Round],
        hands: ONE,
        ..STICKS
    },
    Row {
        name: "Two-section Staff",
        family: FLAIL,
        weight: RARE,
        head: (300, 500),
        handle: (1500, 1800),
        sections: &[2],
        hands: TWO,
        ..STICKS
    },
    Row {
        name: "Three-section Staff",
        family: FLAIL,
        weight: RARE,
        head: (1300, 1500),
        handle: (700, 760),
        sections: &[3],
        hands: TWO,
        ..STICKS
    },
    Row {
        name: "Chigiriki",
        family: FLAIL,
        weight: RARE,
        head: (60, 120),
        handle: (700, 1500),
        tails: &[1],
        hidden: &[Hidden::Chain, Hidden::None],
        hands: TWO,
        ..JOINED
    },
    Row {
        name: "Threshing Flail",
        family: FLAIL,
        tool: true,
        head: (900, 1100),
        handle: (1400, 1600),
        sections: &[2],
        join: &[Join::Thong],
        hands: TWO,
        ..STICKS
    },
];
