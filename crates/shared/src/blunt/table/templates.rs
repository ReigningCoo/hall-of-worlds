//! What the rows share: how often each is rolled, a blank row and one per
//! build to start from, hands, and materials by how often.

use super::{Build, Family, Head, Row};
use crate::blade::Hands;
use crate::blunt::cells::NONE;
use crate::material::Material;

/// How often a row is rolled, by its popularity in books.
pub(super) const COMMON: u64 = 8;
pub(super) const KNOWN: u64 = 4;
pub(super) const RARE: u64 = 2;
/// A family's generic row: most of what is made has no special name.
pub(super) const USUAL: u64 = 16;

pub(super) const ONE: &[Hands] = &[Hands::One];
pub(super) const TWO: &[Hands] = &[Hands::Two];
pub(super) const EITHER: &[Hands] = &[Hands::OneOrTwo];

pub(super) const WOODS: &[(Material, u64)] = &[
    (Material::Ash, 30),
    (Material::Oak, 30),
    (Material::Hickory, 20),
    (Material::Wood, 20),
];
pub(super) const HARDWOODS: &[(Material, u64)] = &[
    (Material::Oak, 40),
    (Material::Hickory, 25),
    (Material::Ash, 25),
    (Material::Ebony, 10),
];
pub(super) const METALS: &[(Material, u64)] = &[
    (Material::Iron, 60),
    (Material::Steel, 25),
    (Material::Bronze, 15),
];
pub(super) const IRON: &[(Material, u64)] = &[(Material::Iron, 70), (Material::Steel, 30)];
pub(super) const LEATHERS: &[(Material, u64)] = &[(Material::Leather, 60), (Material::Rawhide, 40)];
pub(super) const ROPE: &[(Material, u64)] = &[(Material::Hemp, 1)];
pub(super) const KNUCKLE_METALS: &[(Material, u64)] = &[
    (Material::Brass, 40),
    (Material::Iron, 40),
    (Material::Bronze, 10),
    (Material::Lead, 10),
];

pub(super) const BLANK: Row = Row {
    name: "",
    family: Family::Club,
    generic: false,
    weight: KNOWN,
    tool: false,
    build: Build::Shaft,
    head: NONE,
    handle: NONE,
    girth: NONE,
    thickness: (25, 33),
    heads: &[Head::Plain],
    face: &[],
    flanges: &[],
    spikes: &[],
    top: &[],
    back: &[],
    section: &[],
    taper: &[],
    join: &[],
    sections: &[],
    tails: &[],
    hands: &[],
    fittings: &[],
    must: &[],
    hidden: &[],
    head_materials: &[],
    haft_materials: WOODS,
};

/// A stick or staff.
pub(super) const SHAFT: Row = BLANK;

/// A club, of one piece.
pub(super) const CLUB_END: Row = Row {
    build: Build::Thickened,
    heads: &[Head::Thickened, Head::Knob],
    girth: (1500, 3000),
    haft_materials: HARDWOODS,
    ..BLANK
};

/// A head on top of a haft.
pub(super) const TOP_HEAD: Row = Row {
    build: Build::Top,
    heads: &[Head::Knob, Head::Disc, Head::Pear, Head::Flanged],
    girth: (400, 1000),
    head_materials: METALS,
    ..BLANK
};

/// A head across a haft.
pub(super) const SIDE_HEAD: Row = Row {
    build: Build::Side,
    heads: &[Head::Face],
    girth: (400, 800),
    head_materials: METALS,
    ..BLANK
};

/// A head on a join.
pub(super) const JOINED: Row = Row {
    build: Build::Joined,
    heads: &[Head::Weight],
    girth: (500, 1100),
    head_materials: METALS,
    ..BLANK
};

/// Weights on a cord or chain: the haft is the cord.
pub(super) const CORD: Row = Row {
    build: Build::Cord,
    heads: &[Head::Weight],
    girth: (300, 1500),
    thickness: (5, 9),
    head_materials: METALS,
    haft_materials: &[(Material::Iron, 50), (Material::Hemp, 50)],
    ..BLANK
};

/// A handle and a lash: the head is the lash.
pub(super) const LASH: Row = Row {
    build: Build::Lash,
    heads: &[Head::Lash],
    girth: (30, 90),
    thickness: (20, 30),
    head_materials: LEATHERS,
    ..BLANK
};

/// On the hand.
pub(super) const HAND: Row = Row {
    build: Build::Hand,
    heads: &[Head::Bar],
    head: (85, 125),
    girth: (200, 350),
    hands: ONE,
    head_materials: KNUCKLE_METALS,
    haft_materials: KNUCKLE_METALS,
    ..BLANK
};
