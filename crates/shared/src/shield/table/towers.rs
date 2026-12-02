//! Body shields: curved and long ones, long narrow carved ones, and pavises.
//! The generic Tower Shield is only a name.

use super::super::{
    Boss, Construction as C, Design as D, Extra, Extras, Facing as F, Family, Grip, Outline,
    Pattern, Profile, Rim, Width,
};
use super::{ARMS, BARE, BASE, Row};
use crate::material::Material as M;

const TOWER: Row = Row {
    family: Family::Tower,
    generic: Some(D::TowerShield),
    ..BASE
};

/// Carved from one piece, long and narrow, held by a handle behind.
const CARVED: Row = Row {
    constructions: &[(C::Carved, 1)],
    rims: &[(Rim::None, 60), (Rim::Rattan, 40)],
    bosses: &[(Boss::None, 1)],
    grips: &[(Grip::Handle, 1)],
    width: Width::Cm(15, 50),
    ..TOWER
};
const HARDWOODS: &[(M, u64)] = &[(M::Ash, 40), (M::Oak, 30), (M::Ebony, 30)];
const LIGHT_WOODS: &[(M, u64)] = &[(M::Poplar, 40), (M::Willow, 40), (M::Ebony, 20)];

/// One pounded cow hide on a staff, rested on its foot.
const HIDE_ON_STAFF: Row = Row {
    outline: Outline::LongOval,
    width: Width::Share(420, 550),
    constructions: &[(C::Rawhide, 1)],
    bosses: &[(Boss::None, 1)],
    grips: &[(Grip::Staff, 1)],
    extras: Extras::NONE.with(Extra::Staff),
    patterns: &[(Pattern::Strips, 70), (Pattern::Bare, 30)],
    ..TOWER
};

/// Laminated with canvas under gesso and paint, ridged, standing on the
/// ground or held.
const PAVISE: Row = Row {
    generic: Some(D::Pavise),
    outline: Outline::Rectangle,
    constructions: &[(C::Laminated, 1)],
    facings: &[(F::Gesso, 1)],
    bosses: &[(Boss::None, 1)],
    grips: &[(Grip::Handle, 1)],
    profiles: &[(Profile::Ridged, 1)],
    patterns: ARMS,
    ..TOWER
};

pub(super) const TOWERS: &[Row] = &[
    // Only a name: what any body shield is called scaled.
    Row {
        design: D::TowerShield,
        generic: None,
        outline: Outline::CurvedRectangle,
        height: (95, 120),
        width: Width::Cm(60, 85),
        constructions: &[(C::Laminated, 1)],
        ..TOWER
    },
    Row {
        design: D::Scutum,
        weight: 25,
        outline: Outline::CurvedRectangle,
        height: (95, 120),
        width: Width::Cm(60, 85),
        constructions: &[(C::Laminated, 1)],
        facings: &[(F::Leather, 70), (F::Canvas, 30)],
        rims: &[(Rim::Iron, 1)],
        profiles: &[(Profile::Curved, 1)],
        ..TOWER
    },
    Row {
        design: D::OvalScutum,
        weight: 10,
        outline: Outline::LongOval,
        height: (110, 125),
        width: Width::Share(500, 600),
        constructions: &[(C::Laminated, 1)],
        facings: &[(F::Leather, 70), (F::Canvas, 30)],
        bosses: &[(Boss::Spindle, 1)],
        profiles: &[(Profile::Curved, 1)],
        ..TOWER
    },
    Row {
        design: D::Thyreos,
        weight: 10,
        outline: Outline::LongOval,
        height: (100, 120),
        width: Width::Share(500, 600),
        constructions: &[(C::Planks, 50), (C::Laminated, 50)],
        facings: &[(F::Leather, 1)],
        bosses: &[(Boss::Spine, 1)],
        ..TOWER
    },
    Row {
        design: D::Isihlangu,
        weight: 10,
        height: (125, 150),
        ..HIDE_ON_STAFF
    },
    Row {
        design: D::Umbumbuluzo,
        weight: 5,
        height: (100, 110),
        ..HIDE_ON_STAFF
    },
    // Igorot: three prongs at the top to trip or pin, two at the bottom.
    Row {
        design: D::Kalasag,
        weight: 5,
        outline: Outline::Pronged,
        height: (130, 150),
        width: Width::Cm(40, 50),
        mains: HARDWOODS,
        extras: Extras::NONE.with(Extra::Prongs),
        ..CARVED
    },
    Row {
        design: D::Klebit,
        weight: 5,
        outline: Outline::Hexagonal,
        height: (110, 130),
        width: Width::Cm(40, 50),
        mains: LIGHT_WOODS,
        ..CARVED
    },
    Row {
        design: D::Baluse,
        weight: 3,
        outline: Outline::Leaf,
        height: (115, 125),
        width: Width::Cm(25, 30),
        mains: LIGHT_WOODS,
        ..CARVED
    },
    Row {
        design: D::Kurabit,
        weight: 3,
        outline: Outline::Leaf,
        height: (95, 105),
        width: Width::Cm(30, 40),
        mains: LIGHT_WOODS,
        ..CARVED
    },
    Row {
        design: D::Kanta,
        weight: 3,
        outline: Outline::VShaped,
        height: (105, 115),
        width: Width::Cm(35, 45),
        profiles: &[(Profile::Ridged, 1)],
        ..CARVED
    },
    // Maluku: waisted, black with mother-of-pearl, catching a blade.
    Row {
        design: D::Salawaku,
        weight: 3,
        outline: Outline::Hourglass,
        height: (90, 110),
        width: Width::Cm(15, 25),
        grips: &[(Grip::Staff, 1)],
        patterns: &[(Pattern::Lacquer, 1)],
        ..CARVED
    },
    // Solomon Islands parrying shields, as much clubs as shields.
    Row {
        design: D::Qauata,
        weight: 2,
        outline: Outline::Leaf,
        height: (100, 120),
        width: Width::Cm(15, 25),
        mains: HARDWOODS,
        patterns: BARE,
        ..CARVED
    },
    Row {
        design: D::Roromaraugi,
        weight: 1,
        outline: Outline::Leaf,
        height: (145, 150),
        width: Width::Cm(15, 20),
        mains: HARDWOODS,
        patterns: BARE,
        ..CARVED
    },
    Row {
        design: D::Pavise,
        generic: None,
        weight: 15,
        height: (100, 130),
        width: Width::Cm(50, 55),
        ..PAVISE
    },
    Row {
        design: D::HandPavise,
        weight: 10,
        height: (55, 70),
        width: Width::Cm(40, 45),
        ..PAVISE
    },
];
