//! What the simple parts weigh and the cells they take: iron's weights
//! (first guesses from museum pieces: a belt buckle 20 to 45 g, a rivet 4 g,
//! a bodkin 10 g, a broadhead 15 g, a barrel's hoops about 6 kg) scaled by
//! the metal's density.

use super::{BuckleShape, Fitting};
use crate::cask::CaskSize;
use crate::item::Shape;
use crate::material::Material;
use crate::ranged::Head;

/// Iron's weight scaled to `metal`.
pub(super) fn of_metal(iron_grams: u32, metal: Material) -> u32 {
    let iron = Material::Iron.density().max(1);
    (iron_grams * metal.density() / iron).max(1)
}

pub(super) const RIVET_GRAMS: u32 = 4;

pub(super) fn buckle(shape: BuckleShape) -> u32 {
    match shape {
        BuckleShape::Frame => 20,
        BuckleShape::DRing => 15,
        BuckleShape::Double => 30,
        BuckleShape::Roller => 25,
        BuckleShape::Plate => 45,
    }
}

/// An arrowhead's; a bolt head's half as much again.
pub(super) fn head(head: Head, bolt: bool) -> u32 {
    let grams = match head {
        Head::Broadhead => 15,
        Head::Barbed => 14,
        Head::Trilobate => 8,
        Head::Blunt => 20,
        _ => 10,
    };
    if bolt { grams * 3 / 2 } else { grams }
}

/// A cask's set of hoops: a little for each litre it holds.
pub(super) fn hoops(size: CaskSize) -> u32 {
    400 + size.litres() * 40
}

pub(super) fn fitting(fitting: Fitting) -> u32 {
    match fitting {
        Fitting::Ferrule => 60,
        Fitting::ButtSpike => 200,
        Fitting::Langets => 150,
        Fitting::CrossbowLock => 120,
        Fitting::Hinges => 300,
        Fitting::CornerPlates => 200,
        Fitting::ShieldBoss => 450,
        Fitting::ShieldRim => 700,
    }
}

/// A set of hoops' cells: nested, so a cask's width.
pub(super) fn hoops_shape(size: CaskSize) -> Shape {
    let side = match size {
        CaskSize::Pin | CaskSize::Firkin => 2,
        CaskSize::Kilderkin | CaskSize::Barrel => 3,
        _ => 4,
    };
    Shape::rectangle(side, side)
}

/// A weapon head's or prod's cells by its weight, or a prod's length.
pub(super) fn fitted_shape(grams: u32, prod: bool) -> Shape {
    match (prod, grams) {
        (true, _) => Shape::rectangle(4, 1),
        (false, 0..300) => Shape::rectangle(1, 1),
        (false, 300..1200) => Shape::rectangle(1, 2),
        _ => Shape::rectangle(2, 2),
    }
}
