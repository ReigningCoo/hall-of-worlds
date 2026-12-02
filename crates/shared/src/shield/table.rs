//! The designs' rows: what each may be like. Sizes, makes and grips come from
//! the research recorded in `docs/context/research-shields.md`; weights for
//! rolling from how widespread each was. The rows are in `table/`, one file a
//! family, in the order they are rolled from: changing the order changes rolls.

mod bucklers;
mod kites;
mod rounds;
mod towers;

use super::{
    Boss, Construction, Design, Extras, Facing, Family, Grip, Outline, Pattern, Profile, Rim, Width,
};
use crate::material::Material;

/// What a design may be like.
#[derive(Clone, Copy, Debug)]
pub(super) struct Row {
    pub design: Design,
    pub family: Family,
    /// The generic design it is called by when scaled by a roll; `None` for
    /// a generic one.
    pub generic: Option<Design>,
    /// How often it is rolled within its family. 0 is only a name.
    pub weight: u64,
    pub outline: Outline,
    /// Its heights in cm, the least and most, in steps of 5.
    pub height: (u16, u16),
    pub width: Width,
    pub constructions: &'static [(Construction, u64)],
    /// What its main part may be made of, as far as its construction takes
    /// them (`Construction::takes`); empty, or none it takes, for the
    /// construction's own (`Construction::mains`).
    pub mains: &'static [(Material, u64)],
    /// Its facings, among its construction's; empty for any of those.
    pub facings: &'static [(Facing, u64)],
    /// Its rims, among its construction's; empty for any of those.
    pub rims: &'static [(Rim, u64)],
    pub bosses: &'static [(Boss, u64)],
    pub grips: &'static [(Grip, u64)],
    /// How often it has a guige (a strap to sling it by), per cent.
    pub guige: u64,
    pub profiles: &'static [(Profile, u64)],
    /// What it always has.
    pub extras: Extras,
    /// How many darts its hollow holds (0 for none).
    pub hollow: u8,
    pub patterns: &'static [(Pattern, u64)],
}

/// Painted in one or two colours.
pub(super) const PAINTED: &[(Pattern, u64)] = &[
    (Pattern::Plain, 30),
    (Pattern::Halves, 15),
    (Pattern::Quarters, 15),
    (Pattern::Cross, 15),
    (Pattern::SunWheel, 10),
    (Pattern::Bare, 15),
];
/// Mostly a coat of arms.
pub(super) const ARMS: &[(Pattern, u64)] = &[
    (Pattern::Arms, 60),
    (Pattern::Plain, 20),
    (Pattern::Halves, 10),
    (Pattern::Quarters, 10),
];
/// Bright metal, or hammered into a design.
pub(super) const METAL: &[(Pattern, u64)] = &[(Pattern::Bare, 60), (Pattern::Embossed, 40)];
/// Bare, painted or lacquered hide.
pub(super) const HIDE: &[(Pattern, u64)] = &[
    (Pattern::Bare, 50),
    (Pattern::Plain, 30),
    (Pattern::Lacquer, 20),
];
pub(super) const BARE: &[(Pattern, u64)] = &[(Pattern::Bare, 1)];

/// What rows start from: a round shield, painted, flat, held by a fist grip
/// behind a domed boss, planked.
pub(super) const BASE: Row = Row {
    design: Design::RoundShield,
    family: Family::Round,
    generic: None,
    weight: 0,
    outline: Outline::Round,
    height: (50, 100),
    width: Width::Same,
    constructions: &[(Construction::Planks, 1)],
    mains: &[],
    facings: &[],
    rims: &[],
    bosses: &[(Boss::Domed, 1)],
    grips: &[(Grip::Fist, 1)],
    guige: 0,
    profiles: &[(Profile::Flat, 1)],
    extras: Extras::NONE,
    hollow: 0,
    patterns: PAINTED,
};

/// Every row, in the order they are rolled from.
pub(super) fn rows() -> impl Iterator<Item = &'static Row> {
    bucklers::BUCKLERS
        .iter()
        .chain(rounds::ROUNDS)
        .chain(kites::KITES)
        .chain(towers::TOWERS)
}

/// A design's row.
pub(super) fn row(design: Design) -> &'static Row {
    rows()
        .find(|row| row.design == design)
        .expect("every design has a row")
}
