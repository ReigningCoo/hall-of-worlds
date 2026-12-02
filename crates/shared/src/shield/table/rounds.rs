//! Round shields, and the ovals, figures-of-eight, notched shields, adargas
//! and peltas the Round Shield leaf also covers.

use super::super::{
    Boss, Construction as C, Design as D, Facing as F, Family, Grip, Outline, Pattern, Profile,
    Rim, Width,
};
use super::{BASE, HIDE, Row};
use crate::material::Material as M;

const ROUND: Row = Row {
    family: Family::Round,
    generic: Some(D::RoundShield),
    ..BASE
};

/// Longer than wide: called an Oval Shield when scaled.
const OVAL: Row = Row {
    generic: Some(D::OvalShield),
    bosses: &[(Boss::None, 1)],
    grips: &[(Grip::Handle, 1)],
    ..ROUND
};

pub(super) const ROUNDS: &[Row] = &[
    Row {
        design: D::RoundShield,
        generic: None,
        weight: 40,
        height: (45, 100),
        constructions: &[
            (C::Planks, 40),
            (C::Laminated, 15),
            (C::LeatherOverWood, 10),
            (C::Rattan, 5),
            (C::LayeredHide, 5),
            (C::MetalOverWood, 5),
            (C::Metal, 5),
        ],
        bosses: &[(Boss::Domed, 70), (Boss::Conical, 20), (Boss::None, 10)],
        grips: &[(Grip::Fist, 70), (Grip::Enarmes, 30)],
        guige: 50,
        profiles: &[(Profile::Flat, 60), (Profile::Dished, 40)],
        ..ROUND
    },
    Row {
        design: D::VikingShield,
        weight: 25,
        height: (80, 95),
        mains: &[(M::Fir, 1), (M::Linden, 1)],
        facings: &[(F::None, 60), (F::Leather, 25), (F::Rawhide, 15)],
        rims: &[(Rim::Rawhide, 40), (Rim::Leather, 40), (Rim::Iron, 20)],
        guige: 30,
        ..ROUND
    },
    Row {
        design: D::Targe,
        weight: 10,
        height: (45, 55),
        constructions: &[(C::LeatherOverWood, 1)],
        bosses: &[(Boss::Spiked, 40), (Boss::Domed, 30), (Boss::None, 30)],
        grips: &[(Grip::Enarmes, 1)],
        profiles: &[(Profile::Dished, 1)],
        patterns: &[(Pattern::Studs, 70), (Pattern::Embossed, 30)],
        ..ROUND
    },
    Row {
        design: D::Rotella,
        weight: 10,
        height: (55, 60),
        constructions: &[(C::Metal, 60), (C::LeatherOverWood, 40)],
        mains: &[(M::Steel, 1), (M::Linden, 1)],
        bosses: &[(Boss::None, 50), (Boss::Domed, 30), (Boss::Spiked, 20)],
        grips: &[(Grip::Enarmes, 1)],
        profiles: &[(Profile::Dished, 1)],
        patterns: &[
            (Pattern::Embossed, 40),
            (Pattern::Bare, 30),
            (Pattern::Arms, 30),
        ],
        ..ROUND
    },
    Row {
        design: D::Aspis,
        weight: 10,
        height: (80, 100),
        constructions: &[(C::MetalOverWood, 70), (C::LeatherOverWood, 30)],
        mains: &[(M::Poplar, 1), (M::Willow, 1)],
        bosses: &[(Boss::None, 1)],
        grips: &[(Grip::Argive, 1)],
        profiles: &[(Profile::Dished, 1)],
        ..ROUND
    },
    // Late Roman: five plumbatae carried in the hollow behind it (owner).
    Row {
        design: D::Clipeus,
        weight: 5,
        height: (80, 90),
        constructions: &[(C::Laminated, 1)],
        facings: &[(F::Leather, 1)],
        rims: &[(Rim::Rawhide, 1)],
        bosses: &[(Boss::Conical, 1)],
        hollow: 5,
        ..ROUND
    },
    Row {
        design: D::Parma,
        weight: 5,
        height: (90, 90),
        constructions: &[(C::Laminated, 1)],
        facings: &[(F::Leather, 1)],
        rims: &[(Rim::Iron, 1)],
        ..ROUND
    },
    Row {
        design: D::Chimalli,
        weight: 5,
        height: (50, 70),
        constructions: &[(C::Wicker, 70), (C::Carved, 30)],
        facings: &[(F::Feathers, 50), (F::Rawhide, 30), (F::Leather, 20)],
        bosses: &[(Boss::None, 1)],
        grips: &[(Grip::Handle, 1)],
        ..ROUND
    },
    Row {
        design: D::Taming,
        weight: 5,
        height: (50, 70),
        constructions: &[(C::Carved, 50), (C::Rattan, 50)],
        rims: &[(Rim::Rattan, 1)],
        bosses: &[(Boss::None, 1)],
        grips: &[(Grip::Handle, 1)],
        ..ROUND
    },
    // Tengpai: coiled rattan dipped in oil, which doesn't split.
    Row {
        design: D::RattanShield,
        weight: 5,
        height: (60, 80),
        constructions: &[(C::Rattan, 1)],
        bosses: &[(Boss::None, 80), (Boss::Domed, 20)],
        grips: &[(Grip::Handle, 1)],
        patterns: &[(Pattern::Bare, 50), (Pattern::Plain, 50)],
        ..ROUND
    },
    // Bronze Age, probably ceremonial: a replica was cut in two by a sword.
    Row {
        design: D::YetholmShield,
        weight: 2,
        height: (60, 70),
        constructions: &[(C::Sheet, 1)],
        mains: &[(M::Bronze, 1)],
        profiles: &[(Profile::Dished, 1)],
        patterns: &[(Pattern::Embossed, 1)],
        ..ROUND
    },
    Row {
        design: D::OvalShield,
        generic: None,
        weight: 30,
        outline: Outline::Oval,
        height: (70, 110),
        width: Width::Share(600, 750),
        constructions: &[(C::Planks, 50), (C::Laminated, 30), (C::Wicker, 20)],
        bosses: &[(Boss::Domed, 50), (Boss::Spine, 20), (Boss::None, 30)],
        grips: &[(Grip::Fist, 60), (Grip::Handle, 40)],
        ..OVAL
    },
    Row {
        design: D::BoeotianShield,
        weight: 5,
        outline: Outline::Notched,
        height: (85, 95),
        width: Width::Share(700, 800),
        constructions: &[(C::Wicker, 60), (C::Laminated, 40)],
        facings: &[(F::Rawhide, 1)],
        ..OVAL
    },
    // Mycenaean: two lobes, slung by a strap over the shoulder.
    Row {
        design: D::FigureOfEightShield,
        weight: 3,
        outline: Outline::FigureOfEight,
        height: (90, 110),
        width: Width::Share(600, 700),
        constructions: &[(C::Wicker, 1)],
        facings: &[(F::Rawhide, 1)],
        guige: 100,
        patterns: HIDE,
        ..OVAL
    },
    Row {
        design: D::Adarga,
        weight: 5,
        outline: Outline::Adarga,
        height: (50, 90),
        width: Width::Share(850, 1000),
        constructions: &[(C::LayeredHide, 1)],
        patterns: HIDE,
        ..OVAL
    },
    // Thracian light troops' crescent, slung on the back on the march.
    Row {
        design: D::Pelta,
        generic: Some(D::RoundShield),
        weight: 5,
        outline: Outline::Crescent,
        height: (50, 70),
        width: Width::Share(800, 1000),
        constructions: &[(C::Wicker, 1)],
        facings: &[(F::Rawhide, 1)],
        rims: &[(Rim::None, 1)],
        guige: 50,
        patterns: HIDE,
        ..OVAL
    },
];
