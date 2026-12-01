//! Short sticks: rows of the blunt table.

use super::templates::{COMMON, EITHER, IRON, KNOWN, ONE, RARE, SHAFT, USUAL};
use super::{Family, Fitting, Head, Hidden, Row, Section};
use crate::material::Material;

const STICK: Family = Family::Stick;

/// Short sticks, in the order they are rolled from.
pub(super) const STICKS: &[Row] = &[
    Row {
        name: "Stick",
        family: STICK,
        generic: true,
        weight: USUAL,
        handle: (450, 900),
        hands: ONE,
        ..SHAFT
    },
    Row {
        name: "Fist Stick",
        family: STICK,
        generic: true,
        weight: KNOWN,
        handle: (120, 250),
        thickness: (13, 20),
        hands: ONE,
        ..SHAFT
    },
    Row {
        name: "Baston",
        family: STICK,
        weight: COMMON,
        handle: (660, 760),
        thickness: (19, 25),
        section: &[Section::Round],
        hands: ONE,
        haft_materials: &[(Material::Rattan, 6), (Material::Ebony, 2)],
        ..SHAFT
    },
    Row {
        name: "Tonfa",
        family: STICK,
        heads: &[Head::SideHandle],
        handle: (380, 510),
        hands: ONE,
        ..SHAFT
    },
    Row {
        name: "Jitte",
        family: STICK,
        heads: &[Head::Hook],
        handle: (300, 610),
        thickness: (12, 17),
        hidden: &[Hidden::Blade],
        hands: ONE,
        haft_materials: IRON,
        ..SHAFT
    },
    Row {
        name: "Sai",
        family: STICK,
        weight: COMMON,
        heads: &[Head::Prongs],
        handle: (450, 550),
        thickness: (12, 18),
        section: &[Section::Octagonal, Section::Round],
        hands: ONE,
        haft_materials: IRON,
        ..SHAFT
    },
    Row {
        name: "Tanbō",
        family: STICK,
        weight: RARE,
        handle: (600, 1000),
        hands: EITHER,
        ..SHAFT
    },
    Row {
        name: "Tekkan",
        family: STICK,
        handle: (450, 600),
        thickness: (14, 18),
        section: &[Section::Hexagonal, Section::Octagonal],
        hands: ONE,
        haft_materials: IRON,
        ..SHAFT
    },
    Row {
        name: "War Fan",
        family: STICK,
        heads: &[Head::Fan],
        handle: (250, 350),
        thickness: (12, 18),
        hands: ONE,
        haft_materials: IRON,
        ..SHAFT
    },
    Row {
        name: "Yawara",
        family: STICK,
        handle: (150, 250),
        thickness: (18, 24),
        fittings: &[Fitting::Strap],
        must: &[Fitting::Grip],
        hands: ONE,
        ..SHAFT
    },
    Row {
        name: "Kubotan",
        family: STICK,
        weight: RARE,
        handle: (130, 150),
        thickness: (13, 14),
        section: &[Section::Round],
        hands: ONE,
        ..SHAFT
    },
];
