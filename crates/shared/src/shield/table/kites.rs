//! Kite and heater shields: strapped on, pointed at the bottom, for a rider's
//! left side first, then everyone's. Never a boss (the research's never-made
//! list).

use super::super::{
    Boss, Construction as C, Design as D, Extra, Extras, Facing as F, Family, Grip, Outline,
    Profile, Width,
};
use super::{ARMS, BASE, PAINTED, Row};

const KITE: Row = Row {
    family: Family::Kite,
    generic: Some(D::KiteShield),
    outline: Outline::Kite,
    constructions: &[(C::Laminated, 70), (C::LeatherOverWood, 30)],
    bosses: &[(Boss::None, 1)],
    grips: &[(Grip::Enarmes, 1)],
    guige: 100,
    profiles: &[(Profile::Curved, 60), (Profile::Flat, 40)],
    patterns: ARMS,
    ..BASE
};

/// Held by a hand strap, hung by its guige round the neck.
const HEATER: Row = Row {
    generic: Some(D::HeaterShield),
    outline: Outline::Heater,
    grips: &[(Grip::Handle, 1)],
    facings: &[
        (F::Leather, 40),
        (F::Parchment, 25),
        (F::Canvas, 15),
        (F::Gesso, 20),
    ],
    ..KITE
};

pub(super) const KITES: &[Row] = &[
    Row {
        design: D::KiteShield,
        generic: None,
        weight: 40,
        height: (90, 130),
        width: Width::Share(450, 550),
        ..KITE
    },
    Row {
        design: D::FlatToppedKite,
        weight: 15,
        outline: Outline::FlatToppedKite,
        height: (85, 120),
        width: Width::Share(500, 600),
        ..KITE
    },
    Row {
        design: D::HeaterShield,
        generic: None,
        weight: 30,
        height: (60, 90),
        width: Width::Share(700, 800),
        ..HEATER
    },
    // A tournament heater with a notch for the lance.
    Row {
        design: D::Bouche,
        weight: 5,
        outline: Outline::Bouche,
        height: (50, 60),
        width: Width::Share(750, 850),
        constructions: &[(C::Laminated, 1)],
        facings: &[(F::Gesso, 60), (F::Leather, 40)],
        ..HEATER
    },
    // The top sweeping up into a wing over head and neck against sabres.
    Row {
        design: D::HungarianShield,
        weight: 10,
        outline: Outline::Hungarian,
        height: (70, 100),
        width: Width::Share(500, 600),
        profiles: &[(Profile::Flat, 1)],
        extras: Extras::NONE.with(Extra::Point),
        patterns: PAINTED,
        ..KITE
    },
];
