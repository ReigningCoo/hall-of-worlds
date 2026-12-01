//! Staves, and the shovel: rows of the blunt table.

use super::templates::{COMMON, EITHER, HARDWOODS, KNOWN, ONE, RARE, SHAFT, TOP_HEAD, TWO, USUAL};
use super::{Family, Fitting, Head, Hidden, Row, Section, Taper};
use crate::material::Material;

const STAFF: Family = Family::Staff;

/// Staves, in the order they are rolled from.
pub(super) const STAVES: &[Row] = &[
    Row {
        name: "Staff",
        family: STAFF,
        generic: true,
        weight: USUAL,
        handle: (1200, 2700),
        hands: TWO,
        ..SHAFT
    },
    Row {
        name: "Quarterstaff",
        family: STAFF,
        weight: COMMON,
        handle: (1800, 2700),
        section: &[Section::Round],
        fittings: &[Fitting::Ferrule],
        hands: TWO,
        haft_materials: &[(Material::Ash, 3), (Material::Oak, 1)],
        ..SHAFT
    },
    Row {
        name: "Bō",
        family: STAFF,
        handle: (1820, 2700),
        taper: &[Taper::ToEnds],
        hands: TWO,
        haft_materials: HARDWOODS,
        ..SHAFT
    },
    Row {
        name: "Jō",
        family: STAFF,
        handle: (1200, 1300),
        thickness: (24, 30),
        section: &[Section::Round],
        hands: TWO,
        ..SHAFT
    },
    Row {
        name: "Gun",
        family: STAFF,
        weight: RARE,
        handle: (1800, 1850),
        taper: &[Taper::ToTip],
        hands: TWO,
        ..SHAFT
    },
    Row {
        name: "Lathi",
        family: STAFF,
        handle: (600, 1500),
        thickness: (22, 28),
        fittings: &[Fitting::Ferrule],
        hands: EITHER,
        haft_materials: &[(Material::Bamboo, 1)],
        ..SHAFT
    },
    Row {
        name: "Makila",
        family: STAFF,
        weight: RARE,
        heads: &[Head::Knob],
        handle: (1000, 1400),
        thickness: (22, 28),
        must: &[Fitting::Ferrule, Fitting::Strap],
        hidden: &[Hidden::Spike],
        hands: ONE,
        haft_materials: &[(Material::Wood, 1)],
        ..SHAFT
    },
    Row {
        name: "Walking Stick",
        family: STAFF,
        weight: COMMON,
        heads: &[Head::Knob, Head::Crook],
        handle: (850, 1000),
        thickness: (22, 28),
        must: &[Fitting::Ferrule],
        hidden: &[Hidden::Blade, Hidden::None],
        hands: ONE,
        ..SHAFT
    },
    Row {
        name: "Hanbō",
        family: STAFF,
        handle: (880, 920),
        thickness: (24, 30),
        section: &[Section::Round],
        hands: EITHER,
        ..SHAFT
    },
    Row {
        name: "Singlestick",
        family: STAFF,
        handle: (840, 880),
        must: &[Fitting::Basket],
        hands: ONE,
        haft_materials: &[(Material::Ash, 1)],
        ..SHAFT
    },
    Row {
        name: "Naboot",
        family: STAFF,
        weight: RARE,
        handle: (1200, 1500),
        thickness: (28, 34),
        hands: TWO,
        section: &[Section::Round],
        haft_materials: &[(Material::Palm, 1), (Material::Rattan, 1)],
        ..SHAFT
    },
    Row {
        name: "Eku",
        family: STAFF,
        weight: RARE,
        heads: &[Head::Paddle],
        handle: (1500, 1700),
        hands: TWO,
        ..SHAFT
    },
    // A work tool, struck with the flat of its blade.
    Row {
        name: "Shovel",
        family: STAFF,
        weight: KNOWN,
        tool: true,
        heads: &[Head::Spade],
        head: (200, 250),
        handle: (700, 1100),
        girth: (500, 800),
        hands: TWO,
        head_materials: &[(Material::Iron, 1)],
        ..TOP_HEAD
    },
];
