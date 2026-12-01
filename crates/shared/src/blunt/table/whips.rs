//! Whips: rows of the blunt table. A lash may cut, whatever its split (owner's
//! answer, 2026-12-01).

use super::templates::{COMMON, IRON, KNOWN, LASH, ONE, RARE, USUAL};
use super::{Family, Fitting, Head, Row};
use crate::material::Material;

const WHIP: Family = Family::Whip;

/// One piece of rawhide, handle and lash.
const RAWHIDE: &[(Material, u64)] = &[(Material::Rawhide, 1)];

/// Whips, in the order they are rolled from.
pub(super) const WHIPS: &[Row] = &[
    Row {
        name: "Whip",
        family: WHIP,
        generic: true,
        weight: USUAL,
        head: (1000, 4000),
        handle: (200, 500),
        tails: &[1],
        ..LASH
    },
    Row {
        name: "Bullwhip",
        family: WHIP,
        weight: COMMON,
        head: (1000, 6000),
        handle: (200, 300),
        tails: &[1],
        hands: ONE,
        ..LASH
    },
    Row {
        name: "Stockwhip",
        family: WHIP,
        head: (910, 3050),
        handle: (400, 600),
        tails: &[1],
        must: &[Fitting::Keeper],
        ..LASH
    },
    Row {
        name: "Sjambok",
        family: WHIP,
        head: (900, 1500),
        handle: (100, 200),
        girth: (150, 300),
        tails: &[1],
        head_materials: RAWHIDE,
        haft_materials: RAWHIDE,
        ..LASH
    },
    Row {
        name: "Knout",
        family: WHIP,
        head: (600, 800),
        handle: (330, 370),
        girth: (150, 300),
        tails: &[1, 3],
        spikes: &[true],
        head_materials: RAWHIDE,
        ..LASH
    },
    Row {
        name: "Nagaika",
        family: WHIP,
        weight: RARE,
        head: (400, 600),
        handle: (420, 460),
        girth: (80, 120),
        must: &[Fitting::Strap],
        ..LASH
    },
    Row {
        name: "Scourge",
        family: WHIP,
        weight: KNOWN,
        head: (400, 600),
        handle: (200, 400),
        girth: (20, 40),
        tails: &[3, 5],
        ..LASH
    },
    Row {
        name: "Cat o' Nine Tails",
        family: WHIP,
        head: (600, 750),
        handle: (850, 950),
        girth: (15, 25),
        tails: &[9],
        head_materials: &[(Material::Hemp, 1)],
        ..LASH
    },
    Row {
        name: "Chain Whip",
        family: WHIP,
        heads: &[Head::Rods],
        head: (1000, 2500),
        handle: (120, 200),
        girth: (40, 80),
        sections: &[7, 9, 13],
        head_materials: IRON,
        ..LASH
    },
    Row {
        name: "Riding Crop",
        family: WHIP,
        weight: COMMON,
        head: (30, 100),
        handle: (450, 700),
        tails: &[1],
        ..LASH
    },
    Row {
        name: "Quirt",
        family: WHIP,
        weight: RARE,
        head: (400, 600),
        handle: (200, 300),
        tails: &[1, 2],
        ..LASH
    },
];
