//! The designs' rows: what each may be like. Sizes and draw weights came from
//! the research recorded in `docs/context/research-ranged-weapons.md`; weights
//! for rolling from how well known each name is. The rows are in `table/`, one
//! file per group of families, in the order they are rolled from: changing the
//! order changes rolls.

mod bows;
mod crossbows;
mod entangling;
mod thrown;
mod tubes;

use super::{Design, Family, Profile, Spanning};
use crate::item::Shape;
use crate::material::Material;

/// What cells a weapon takes at an ordinary size.
#[derive(Clone, Copy, Debug)]
pub(super) enum Cells {
    /// So many wide, and a cell long for each so many millimetres of its
    /// length (at least one, at most `MAX_SHAPE_SIDE`).
    Long { wide: u8, per_mm: u16 },
    /// As wide as long, a cell a side for each so many millimetres of its
    /// width: rings and nets laid flat.
    Square { per_mm: u16 },
    /// Always these, whatever its length: coiled, folded or flat.
    Fixed(Shape),
}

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
    /// Its length in millimetres, the shortest and longest: a bow's, a
    /// crossbow's stock, a sling's cords, a staff sling's staff, a chakram's
    /// width, a net's width, a lasso's rope, a blowgun's tube.
    pub length: (u16, u16),
    /// Its draw in kgf, the least and most, for bows and those crossbows
    /// whose design limits it beyond their spanning's (`Spanning::draw`).
    pub draw: (u16, u16),
    /// What it weighs at its shortest and longest, made of its first main
    /// material, for those not worked out from their draw (not bows or
    /// crossbows).
    pub grams: (u32, u32),
    /// What its main part is made of: a bow's limbs, a crossbow's prod, a
    /// sling's cords, a staff sling's staff, a dart's head, a club or
    /// boomerang, bolas' weights, a net's twine, a lasso's rope, a blowgun's
    /// tube, a spear-thrower.
    pub mains: &'static [(Material, u64)],
    /// What its second part is made of, if it has one: a bow's string, a
    /// crossbow's stock, a sling's pouch, a staff sling's cords, a dart's
    /// shaft, bolas' cords, a net's weights, a spear-thrower's hook.
    pub seconds: &'static [(Material, u64)],
    /// A bow's profiles.
    pub profiles: &'static [(Profile, u64)],
    /// A crossbow's spanning classes.
    pub spannings: &'static [(Spanning, u64)],
    /// How many of something it has (bolas' weights), the least and most.
    pub count: (u8, u8),
    pub cells: Cells,
    /// How many hands it takes: 1 or 2.
    pub hands: u8,
}

/// What rows start from: one hand, a cell for each 25 cm.
pub(super) const BASE: Row = Row {
    design: Design::Bow,
    family: Family::Bow,
    generic: None,
    weight: 0,
    length: (0, 0),
    draw: (0, 0),
    grams: (0, 0),
    mains: &[],
    seconds: &[],
    profiles: &[],
    spannings: &[],
    count: (0, 0),
    cells: Cells::Long {
        wide: 1,
        per_mm: 250,
    },
    hands: 1,
};

/// Every row, in the order they are rolled from.
pub(super) fn rows() -> impl Iterator<Item = &'static Row> {
    bows::BOWS
        .iter()
        .chain(crossbows::CROSSBOWS)
        .chain(thrown::THROWN)
        .chain(entangling::ENTANGLING)
        .chain(tubes::TUBES)
}

/// A design's row.
pub(super) fn row(design: Design) -> &'static Row {
    rows()
        .find(|row| row.design == design)
        .expect("every design has a row")
}
