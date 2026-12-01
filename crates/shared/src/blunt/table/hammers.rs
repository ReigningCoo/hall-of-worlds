//! War hammers, picks, blunt polearms and hammers as tools: rows of the blunt
//! table.

use super::templates::{EITHER, KNOWN, ONE, RARE, SIDE_HEAD, TWO, USUAL};
use super::{Back, Face, Family, Fitting, Head, Row, Top};
use crate::material::Material;

const HAMMER: Family = Family::Hammer;

/// Hammers, in the order they are rolled from.
pub(super) const HAMMERS: &[Row] = &[
    Row {
        name: "War Hammer",
        family: HAMMER,
        generic: true,
        weight: USUAL,
        head: (80, 220),
        handle: (400, 800),
        ..SIDE_HEAD
    },
    Row {
        name: "Maul",
        family: HAMMER,
        generic: true,
        weight: KNOWN,
        heads: &[Head::Face, Head::Block],
        head: (120, 300),
        handle: (800, 1500),
        girth: (800, 2200),
        hands: TWO,
        head_materials: &[(Material::Iron, 4), (Material::Lead, 2), (Material::Oak, 2)],
        ..SIDE_HEAD
    },
    Row {
        name: "Pole Hammer",
        family: HAMMER,
        generic: true,
        weight: KNOWN,
        head: (150, 350),
        handle: (1500, 2100),
        thickness: (30, 38),
        hands: TWO,
        ..SIDE_HEAD
    },
    Row {
        name: "Horseman's Pick",
        family: HAMMER,
        heads: &[Head::Pick],
        head: (120, 220),
        handle: (450, 650),
        girth: (400, 600),
        back: &[Back::Peen],
        hands: ONE,
        ..SIDE_HEAD
    },
    Row {
        name: "Obuch",
        family: HAMMER,
        weight: RARE,
        head: (100, 180),
        handle: (800, 1000),
        back: &[Back::Beak],
        hands: ONE,
        ..SIDE_HEAD
    },
    Row {
        name: "Ōtsuchi",
        family: HAMMER,
        weight: RARE,
        heads: &[Head::Block],
        head: (250, 400),
        handle: (1500, 1850),
        girth: (8000, 14000),
        thickness: (35, 45),
        hands: TWO,
        head_materials: &[(Material::Oak, 1)],
        ..SIDE_HEAD
    },
    Row {
        name: "Sagaris",
        family: HAMMER,
        weight: RARE,
        head: (100, 180),
        handle: (500, 900),
        back: &[Back::Spike, Back::Beak],
        hands: EITHER,
        ..SIDE_HEAD
    },
    Row {
        name: "Lucerne Hammer",
        family: HAMMER,
        head: (150, 250),
        handle: (1500, 1700),
        thickness: (30, 38),
        face: &[Face::Split],
        back: &[Back::Beak],
        top: &[Top::LongSpike],
        must: &[Fitting::Langets],
        hands: TWO,
        ..SIDE_HEAD
    },
    Row {
        name: "Bec de Corbin",
        family: HAMMER,
        heads: &[Head::Pick],
        head: (150, 250),
        handle: (1500, 2000),
        thickness: (30, 38),
        back: &[Back::Peen],
        top: &[Top::ShortSpike],
        hands: TWO,
        ..SIDE_HEAD
    },
    // Work tools, weapons until there are trades for them.
    Row {
        name: "Hammer",
        family: HAMMER,
        tool: true,
        head: (90, 140),
        handle: (250, 350),
        girth: (1200, 1800),
        back: &[Back::Claw, Back::Peen, Back::Wedge],
        hands: ONE,
        ..SIDE_HEAD
    },
    Row {
        name: "Mallet",
        family: HAMMER,
        tool: true,
        heads: &[Head::Block],
        head: (120, 180),
        handle: (250, 350),
        girth: (3000, 6000),
        hands: ONE,
        head_materials: &[(Material::Oak, 3), (Material::Rawhide, 1)],
        ..SIDE_HEAD
    },
    Row {
        name: "Sledgehammer",
        family: HAMMER,
        tool: true,
        head: (150, 250),
        handle: (500, 1000),
        girth: (2000, 4500),
        face: &[Face::Flat],
        back: &[Back::None],
        hands: TWO,
        head_materials: &[(Material::Steel, 1)],
        ..SIDE_HEAD
    },
    Row {
        name: "Pickaxe",
        family: HAMMER,
        tool: true,
        heads: &[Head::Pick],
        head: (350, 500),
        handle: (850, 950),
        girth: (500, 900),
        back: &[Back::Pick, Back::Adze],
        hands: TWO,
        ..SIDE_HEAD
    },
    Row {
        name: "Splitting Maul",
        family: HAMMER,
        tool: true,
        head: (150, 250),
        handle: (800, 900),
        girth: (1800, 2500),
        back: &[Back::Wedge],
        hands: TWO,
        head_materials: &[(Material::Steel, 1)],
        ..SIDE_HEAD
    },
];
