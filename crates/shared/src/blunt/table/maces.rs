//! Maces: rows of the blunt table.

use super::templates::{COMMON, EITHER, KNOWN, ONE, RARE, TOP_HEAD, TWO, USUAL, WOODS};
use super::{Family, Fitting, Head, Row, Top};
use crate::material::Material;

const MACE: Family = Family::Mace;

/// Maces, in the order they are rolled from.
pub(super) const MACES: &[Row] = &[
    Row {
        name: "Mace",
        family: MACE,
        generic: true,
        weight: USUAL,
        head: (80, 150),
        handle: (350, 550),
        ..TOP_HEAD
    },
    Row {
        name: "Long Mace",
        family: MACE,
        generic: true,
        weight: KNOWN,
        head: (100, 250),
        handle: (700, 1500),
        girth: (600, 1200),
        hands: TWO,
        ..TOP_HEAD
    },
    Row {
        name: "Flanged Mace",
        family: MACE,
        heads: &[Head::Flanged],
        head: (120, 150),
        handle: (380, 520),
        girth: (500, 700),
        flanges: &[6, 7, 8],
        ..TOP_HEAD
    },
    Row {
        name: "Morning Star",
        family: MACE,
        weight: COMMON,
        heads: &[Head::SpikedBall],
        head: (100, 200),
        handle: (450, 2100),
        girth: (600, 1500),
        top: &[Top::LongSpike, Top::ShortSpike],
        fittings: &[Fitting::Langets],
        head_materials: &[(Material::Oak, 2), (Material::Iron, 2)],
        ..TOP_HEAD
    },
    Row {
        name: "Gada",
        family: MACE,
        weight: COMMON,
        heads: &[Head::Knob],
        head: (120, 250),
        handle: (400, 800),
        girth: (1500, 3000),
        top: &[Top::ShortSpike],
        hands: EITHER,
        ..TOP_HEAD
    },
    Row {
        name: "Pernach",
        family: MACE,
        weight: RARE,
        heads: &[Head::Flanged],
        head: (100, 140),
        handle: (400, 500),
        girth: (500, 700),
        flanges: &[6],
        hands: ONE,
        ..TOP_HEAD
    },
    Row {
        name: "Bulawa",
        family: MACE,
        weight: RARE,
        heads: &[Head::Knob, Head::Pear],
        head: (70, 110),
        handle: (350, 550),
        top: &[Top::None],
        hands: ONE,
        ..TOP_HEAD
    },
    Row {
        name: "Goedendag",
        family: MACE,
        weight: RARE,
        heads: &[Head::Thickened],
        head: (150, 250),
        handle: (900, 1300),
        girth: (2000, 4000),
        top: &[Top::LongSpike],
        hands: TWO,
        head_materials: &[],
        haft_materials: WOODS,
        ..TOP_HEAD
    },
    Row {
        name: "Plançon à Picot",
        family: MACE,
        weight: RARE,
        heads: &[Head::Thickened],
        head: (100, 200),
        handle: (900, 1400),
        girth: (300, 600),
        top: &[Top::LongSpike],
        must: &[Fitting::Bands],
        hands: TWO,
        ..TOP_HEAD
    },
    Row {
        name: "Aklys",
        family: MACE,
        weight: RARE,
        heads: &[Head::Knob],
        head: (60, 120),
        handle: (300, 450),
        girth: (1500, 2500),
        spikes: &[true],
        must: &[Fitting::Strap],
        hands: ONE,
        head_materials: &[],
        ..TOP_HEAD
    },
];
