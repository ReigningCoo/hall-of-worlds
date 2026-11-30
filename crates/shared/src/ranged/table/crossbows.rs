//! Crossbows, by how they are spanned: the spanning class sets the draw
//! (`Spanning::draw`) unless the design limits it. Their spanning tools are
//! their own items (PR 2), shortening reloads, never required.

use super::super::{Design as D, Family, Spanning as S};
use super::{BASE, Cells, Row};
use crate::material::Material as M;

const PRODS: &[(M, u64)] = &[
    (M::Ash, 25),
    (M::Yew, 20),
    (M::Elm, 15),
    (M::Horn, 30),
    (M::Steel, 10),
];
const STOCKS: &[(M, u64)] = &[
    (M::Walnut, 25),
    (M::Oak, 25),
    (M::Beech, 20),
    (M::Ash, 15),
    (M::Maple, 15),
];

/// Two wide for the prod across the stock.
const CROSSBOW: Row = Row {
    family: Family::Crossbow,
    mains: PRODS,
    seconds: STOCKS,
    spannings: &[(S::Hand, 1)],
    cells: Cells::Long {
        wide: 2,
        per_mm: 200,
    },
    hands: 2,
    ..BASE
};

pub(super) const CROSSBOWS: &[Row] = &[
    Row {
        design: D::Crossbow,
        weight: 40,
        length: (700, 1000),
        spannings: &[(S::BeltHook, 3), (S::GoatsFoot, 3), (S::Pulley, 1)],
        ..CROSSBOW
    },
    Row {
        design: D::LightCrossbow,
        weight: 30,
        length: (600, 800),
        mains: &[(M::Ash, 30), (M::Yew, 25), (M::Elm, 20), (M::Horn, 25)],
        spannings: &[(S::Hand, 3), (S::GoatsFoot, 1)],
        ..CROSSBOW
    },
    Row {
        design: D::HeavyCrossbow,
        weight: 10,
        length: (900, 1100),
        mains: &[(M::Steel, 3), (M::Horn, 1)],
        spannings: &[(S::Windlass, 2), (S::Cranequin, 1)],
        ..CROSSBOW
    },
    Row {
        design: D::Arbalest,
        generic: Some(D::HeavyCrossbow),
        weight: 5,
        length: (950, 1150),
        mains: &[(M::Steel, 1)],
        spannings: &[(S::Windlass, 1)],
        ..CROSSBOW
    },
    // A belly-bow: spanned by leaning on a slider.
    Row {
        design: D::Gastraphetes,
        generic: Some(D::Crossbow),
        weight: 2,
        length: (1000, 1200),
        draw: (50, 80),
        mains: &[(M::Horn, 1)],
        ..CROSSBOW
    },
    // A magazine of 7 to 10 worked by a lever: little strength, short range.
    Row {
        design: D::RepeatingCrossbow,
        generic: Some(D::Crossbow),
        weight: 3,
        length: (700, 900),
        mains: &[(M::Bamboo, 2), (M::Ash, 1)],
        spannings: &[(S::Lever, 1)],
        ..CROSSBOW
    },
    // Shoots stone, clay or lead balls: blunt and quiet, for birds.
    Row {
        design: D::BulletCrossbow,
        generic: Some(D::LightCrossbow),
        weight: 2,
        length: (600, 800),
        draw: (20, 40),
        mains: &[(M::Ash, 1), (M::Yew, 1)],
        ..CROSSBOW
    },
    // The Skåne lockbow: a string in a groove, a peg to let it go.
    Row {
        design: D::Lockbow,
        generic: Some(D::Crossbow),
        weight: 2,
        length: (800, 1000),
        draw: (68, 86),
        mains: &[(M::Ash, 1), (M::Yew, 1), (M::Juniper, 1)],
        spannings: &[(S::Hand, 1), (S::BeltHook, 1)],
        ..CROSSBOW
    },
    // The bolt runs down a barrel.
    Row {
        design: D::Slurbow,
        generic: Some(D::Crossbow),
        weight: 1,
        length: (800, 1000),
        draw: (60, 100),
        spannings: &[(S::BeltHook, 1), (S::GoatsFoot, 1)],
        ..CROSSBOW
    },
];
