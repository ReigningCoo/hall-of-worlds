//! Bows. A self bow is about its archer's height, a composite much shorter
//! for the same power; metal bows are far rarer and ask much more Strength
//! (owner, 2026-11-29). Construction follows from the limbs' material.

use super::super::{Design as D, Family, Profile as P};
use super::{BASE, Cells, Row};
use crate::material::Material as M;

const SELF_WOODS: &[(M, u64)] = &[
    (M::Yew, 40),
    (M::Elm, 20),
    (M::Ash, 15),
    (M::Hazel, 10),
    (M::Hickory, 10),
    (M::Oak, 5),
];
const PLAIN_WOODS: &[(M, u64)] = &[
    (M::Elm, 25),
    (M::Ash, 25),
    (M::Hazel, 20),
    (M::Juniper, 10),
    (M::Yew, 10),
    (M::Willow, 10),
];
const STRINGS: &[(M, u64)] = &[
    (M::Linen, 30),
    (M::Hemp, 30),
    (M::Sinew, 15),
    (M::Gut, 15),
    (M::Silk, 10),
];
const EASTERN_STRINGS: &[(M, u64)] = &[(M::Silk, 50), (M::Sinew, 40), (M::Gut, 10)];
const HORN: &[(M, u64)] = &[(M::Horn, 1)];
const STRAIGHT: &[(P, u64)] = &[(P::Straight, 1)];

const BOW: Row = Row {
    family: Family::Bow,
    mains: SELF_WOODS,
    seconds: STRINGS,
    profiles: STRAIGHT,
    hands: 2,
    ..BASE
};

const fn generic(design: D) -> Option<D> {
    Some(design)
}

pub(super) const BOWS: &[Row] = &[
    // Only a name: what a specific bow of no clearer kind is called scaled.
    Row {
        design: D::Bow,
        length: (1000, 2000),
        draw: (15, 80),
        ..BOW
    },
    Row {
        design: D::ShortBow,
        weight: 30,
        length: (1000, 1400),
        draw: (15, 30),
        mains: PLAIN_WOODS,
        profiles: &[(P::Straight, 3), (P::Deflex, 1)],
        ..BOW
    },
    Row {
        design: D::Longbow,
        weight: 25,
        length: (1650, 2100),
        draw: (35, 80),
        ..BOW
    },
    Row {
        design: D::Flatbow,
        weight: 8,
        length: (1500, 1800),
        draw: (15, 40),
        mains: &[(M::Elm, 30), (M::Ash, 30), (M::Hickory, 20), (M::Maple, 20)],
        ..BOW
    },
    Row {
        design: D::CompositeBow,
        weight: 15,
        length: (1100, 1400),
        draw: (25, 70),
        mains: HORN,
        seconds: EASTERN_STRINGS,
        profiles: &[(P::Reflex, 1), (P::Recurve, 1)],
        ..BOW
    },
    Row {
        design: D::RecurveBow,
        weight: 10,
        length: (1100, 1700),
        draw: (15, 45),
        mains: &[(M::Horn, 50), (M::Yew, 25), (M::Elm, 25)],
        profiles: &[(P::Recurve, 1)],
        ..BOW
    },
    Row {
        design: D::EnglishLongbow,
        generic: generic(D::Longbow),
        weight: 8,
        length: (1870, 2110),
        draw: (45, 84),
        mains: &[(M::Yew, 1)],
        seconds: &[(M::Hemp, 2), (M::Linen, 1)],
        ..BOW
    },
    Row {
        design: D::WelshBow,
        generic: generic(D::Longbow),
        weight: 3,
        length: (1700, 1900),
        draw: (35, 60),
        mains: &[(M::Elm, 1)],
        ..BOW
    },
    Row {
        design: D::HolmegaardBow,
        generic: generic(D::Flatbow),
        weight: 2,
        length: (1700, 1800),
        draw: (20, 40),
        mains: &[(M::Elm, 1)],
        seconds: &[(M::Sinew, 1), (M::Gut, 1)],
        ..BOW
    },
    Row {
        design: D::TurkishBow,
        generic: generic(D::CompositeBow),
        weight: 4,
        length: (1050, 1150),
        draw: (35, 55),
        mains: HORN,
        seconds: EASTERN_STRINGS,
        profiles: &[(P::Reflex, 1)],
        ..BOW
    },
    Row {
        design: D::MongolBow,
        generic: generic(D::CompositeBow),
        weight: 5,
        length: (1300, 1600),
        draw: (35, 70),
        mains: HORN,
        seconds: EASTERN_STRINGS,
        profiles: &[(P::Recurve, 1)],
        ..BOW
    },
    Row {
        design: D::ManchuBow,
        generic: generic(D::CompositeBow),
        weight: 2,
        length: (1800, 1960),
        draw: (50, 70),
        mains: HORN,
        seconds: EASTERN_STRINGS,
        profiles: &[(P::Recurve, 1)],
        ..BOW
    },
    Row {
        design: D::Gakgung,
        generic: generic(D::CompositeBow),
        weight: 2,
        length: (1050, 1250),
        draw: (20, 45),
        mains: HORN,
        seconds: EASTERN_STRINGS,
        profiles: &[(P::Reflex, 1)],
        ..BOW
    },
    // Asymmetric, held a third of the way up.
    Row {
        design: D::Yumi,
        generic: generic(D::Bow),
        weight: 4,
        length: (2120, 2450),
        draw: (10, 30),
        mains: &[(M::Bamboo, 1)],
        seconds: &[(M::Hemp, 2), (M::Silk, 1)],
        profiles: &[(P::Reflex, 1)],
        cells: Cells::Long {
            wide: 1,
            per_mm: 300,
        },
        ..BOW
    },
    // Very rare; indifferent to damp. No measured draw: the owner's rule
    // asks much more Strength (`STRENGTH_METAL_PERCENT`).
    Row {
        design: D::SteelBow,
        generic: generic(D::Bow),
        weight: 1,
        length: (880, 1080),
        draw: (45, 80),
        mains: &[(M::Steel, 20), (M::Bronze, 4), (M::Mithril, 1)],
        seconds: &[(M::Linen, 1), (M::Silk, 1)],
        profiles: &[(P::Straight, 1), (P::Recurve, 1)],
        ..BOW
    },
];
