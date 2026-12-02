//! Bucklers, fist shields and parrying shields: held in the fist at arm's
//! length, moving with the sword hand.

use super::super::{
    Boss, Construction as C, Design as D, Extra, Extras, Family, Grip, Outline, Pattern, Profile,
    Width,
};
use super::{BARE, BASE, HIDE, METAL, Row};
use crate::material::Material as M;

const BUCKLER: Row = Row {
    family: Family::Buckler,
    generic: Some(D::Buckler),
    outline: Outline::Round,
    width: Width::Same,
    bosses: &[(Boss::Domed, 1)],
    patterns: METAL,
    ..BASE
};

const fn generic(design: D) -> Option<D> {
    Some(design)
}

pub(super) const BUCKLERS: &[Row] = &[
    Row {
        design: D::Buckler,
        generic: None,
        weight: 40,
        height: (20, 45),
        constructions: &[
            (C::Metal, 50),
            (C::LeatherOverWood, 20),
            (C::LayeredHide, 15),
            (C::Rattan, 15),
        ],
        bosses: &[(Boss::Domed, 60), (Boss::Conical, 20), (Boss::Spiked, 20)],
        patterns: &[
            (Pattern::Bare, 50),
            (Pattern::Plain, 20),
            (Pattern::Studs, 15),
            (Pattern::Embossed, 15),
        ],
        ..BUCKLER
    },
    Row {
        design: D::Targhetta,
        weight: 15,
        outline: Outline::Square,
        height: (30, 35),
        width: Width::Cm(30, 30),
        constructions: &[(C::Metal, 1)],
        mains: &[(M::Steel, 1)],
        bosses: &[(Boss::None, 1)],
        ..BUCKLER
    },
    Row {
        design: D::Dhal,
        weight: 15,
        height: (35, 45),
        constructions: &[(C::LayeredHide, 70), (C::Metal, 30)],
        mains: &[(M::Rawhide, 1), (M::Steel, 1)],
        grips: &[(Grip::Handle, 1)],
        profiles: &[(Profile::RolledEdge, 50), (Profile::Dished, 50)],
        patterns: HIDE,
        ..BUCKLER
    },
    Row {
        design: D::PeuriseTeumaga,
        weight: 5,
        height: (25, 35),
        constructions: &[(C::Sheet, 1)],
        bosses: &[(Boss::None, 1)],
        grips: &[(Grip::Handle, 1)],
        profiles: &[(Profile::Dished, 1)],
        patterns: &[(Pattern::Embossed, 1)],
        ..BUCKLER
    },
    Row {
        design: D::PeuriseAwe,
        weight: 5,
        height: (35, 45),
        constructions: &[(C::Rattan, 1)],
        mains: &[(M::Rattan, 1)],
        bosses: &[(Boss::None, 1)],
        grips: &[(Grip::Handle, 1)],
        patterns: &[(Pattern::Studs, 1)],
        ..BUCKLER
    },
    Row {
        design: D::LanternShield,
        weight: 2,
        outline: Outline::Square,
        height: (35, 40),
        width: Width::Cm(35, 40),
        constructions: &[(C::Metal, 1)],
        mains: &[(M::Steel, 1)],
        bosses: &[(Boss::None, 1)],
        extras: Extras::NONE.with(Extra::Lantern).with(Extra::Spike),
        ..BUCKLER
    },
    // Two blackbuck horns joined by crossbars, steel-tipped, tip to tip.
    Row {
        design: D::Madu,
        generic: generic(D::Madu),
        weight: 3,
        outline: Outline::Horns,
        height: (60, 90),
        width: Width::Cm(10, 20),
        constructions: &[(C::Carved, 1)],
        mains: &[(M::Horn, 1)],
        bosses: &[(Boss::None, 1)],
        grips: &[(Grip::Handle, 1)],
        extras: Extras::NONE.with(Extra::Horns),
        patterns: BARE,
        ..BUCKLER
    },
    Row {
        design: D::HookShield,
        weight: 3,
        outline: Outline::Square,
        height: (30, 40),
        width: Width::Cm(30, 35),
        constructions: &[(C::Metal, 1)],
        mains: &[(M::Iron, 1)],
        bosses: &[(Boss::Spiked, 50), (Boss::None, 50)],
        extras: Extras::NONE.with(Extra::Prongs),
        patterns: BARE,
        ..BUCKLER
    },
];
