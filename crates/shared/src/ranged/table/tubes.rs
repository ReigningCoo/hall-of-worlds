//! Blowguns and spear-throwers: breath alone, or a lever for the arm.

use super::super::{Design as D, Family};
use super::{BASE, Row};
use crate::material::Material as M;

const SPEAR_THROWER: Row = Row {
    family: Family::SpearThrower,
    mains: &[
        (M::Ash, 25),
        (M::Acacia, 25),
        (M::Oak, 20),
        (M::Juniper, 15),
        (M::Maple, 15),
    ],
    // The hook or spur the dart's butt sits against.
    seconds: &[(M::Bone, 50), (M::Horn, 30), (M::Oak, 20)],
    ..BASE
};

pub(super) const TUBES: &[Row] = &[
    // Quiet and weak, its darts nearly always poisoned.
    Row {
        design: D::Blowgun,
        family: Family::Blowgun,
        weight: 3,
        length: (500, 1600),
        grams: (150, 700),
        mains: &[(M::Bamboo, 60), (M::Palm, 25), (M::Rattan, 15)],
        hands: 2,
        ..BASE
    },
    // Borneo's: long, bored from hardwood.
    Row {
        design: D::Sumpitan,
        family: Family::Blowgun,
        generic: Some(D::Blowgun),
        weight: 1,
        length: (1800, 2100),
        grams: (1200, 2000),
        mains: &[(M::Palm, 1), (M::Ebony, 1)],
        hands: 2,
        ..BASE
    },
    Row {
        design: D::SpearThrower,
        weight: 3,
        length: (500, 880),
        grams: (150, 400),
        ..SPEAR_THROWER
    },
    Row {
        design: D::Atlatl,
        generic: Some(D::SpearThrower),
        weight: 3,
        length: (500, 700),
        grams: (150, 300),
        ..SPEAR_THROWER
    },
    // Also a bowl, a knife and a fire saw.
    Row {
        design: D::Woomera,
        generic: Some(D::SpearThrower),
        weight: 2,
        length: (610, 910),
        grams: (250, 450),
        mains: &[(M::Acacia, 2), (M::Mopane, 1)],
        seconds: &[(M::Acacia, 1)],
        ..SPEAR_THROWER
    },
];
