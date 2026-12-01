//! Knuckledusters and the cestus: rows of the blunt table.

use super::templates::{COMMON, HAND, KNOWN, RARE, USUAL};
use super::{Family, Head, Row};
use crate::material::Material;

const FIST: Family = Family::Fist;

/// Fist weapons, in the order they are rolled from.
pub(super) const FISTS: &[Row] = &[
    Row {
        name: "Knuckles",
        family: FIST,
        generic: true,
        weight: USUAL,
        ..HAND
    },
    Row {
        name: "Brass Knuckles",
        family: FIST,
        weight: COMMON,
        spikes: &[false],
        ..HAND
    },
    Row {
        name: "Tekkō",
        family: FIST,
        weight: KNOWN,
        head: (95, 125),
        spikes: &[true],
        head_materials: &[(Material::Iron, 1)],
        ..HAND
    },
    Row {
        name: "Vajra-mushti",
        family: FIST,
        weight: RARE,
        head: (85, 95),
        spikes: &[true],
        ..HAND
    },
    Row {
        name: "Cestus",
        family: FIST,
        weight: KNOWN,
        heads: &[Head::Wraps],
        girth: (1500, 3000),
        head_materials: &[(Material::Leather, 1)],
        ..HAND
    },
];
