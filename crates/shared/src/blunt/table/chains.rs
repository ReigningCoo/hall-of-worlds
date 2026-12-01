//! Weights on chains and cords with no handle: rows of the blunt table.

use super::templates::{CORD, EITHER, IRON, KNOWN, ONE, RARE, ROPE, TWO, USUAL};
use super::{Family, Head, Row};

const CHAIN: Family = Family::Chain;

/// Chain and cord weapons, in the order they are rolled from.
pub(super) const CHAINS: &[Row] = &[
    Row {
        name: "Chain Weapon",
        family: CHAIN,
        generic: true,
        weight: USUAL,
        head: (30, 100),
        handle: (500, 2000),
        ..CORD
    },
    Row {
        name: "Meteor Hammer",
        family: CHAIN,
        weight: KNOWN,
        head: (40, 80),
        handle: (3000, 6000),
        girth: (800, 1800),
        tails: &[1, 2],
        hands: TWO,
        ..CORD
    },
    Row {
        name: "Rope Dart",
        family: CHAIN,
        heads: &[Head::Dart],
        head: (80, 150),
        handle: (3000, 5000),
        girth: (150, 300),
        tails: &[1],
        hands: TWO,
        haft_materials: ROPE,
        ..CORD
    },
    Row {
        name: "Kusari-fundo",
        family: CHAIN,
        head: (25, 45),
        handle: (300, 1200),
        girth: (300, 600),
        thickness: (4, 7),
        tails: &[2],
        hands: EITHER,
        haft_materials: IRON,
        ..CORD
    },
    Row {
        name: "Surujin",
        family: CHAIN,
        weight: RARE,
        head: (30, 60),
        handle: (2000, 3000),
        girth: (500, 1200),
        tails: &[2],
        hands: TWO,
        haft_materials: ROPE,
        ..CORD
    },
    Row {
        name: "Slungshot",
        family: CHAIN,
        head: (40, 70),
        handle: (500, 1000),
        girth: (500, 1000),
        tails: &[1],
        hands: ONE,
        haft_materials: ROPE,
        ..CORD
    },
];
