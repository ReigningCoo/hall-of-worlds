//! The Tannery (`Craft::Tannery`, leatherwork plan PR 6): wooden, 1 × 3.
//! Its first two cells hold the Vat: a big square tub of oak staves bound
//! with iron bands, full nearly to the brim with dark tan liquor and a hide
//! showing in it. Its third is the fleshing beam: a log leaning from the
//! floor up onto a pair of legs, with a hide over its top, and a stack of
//! folded hides beside it.

use bevy::prelude::*;
use shared::furniture::{Material, Piece, Stone, Wood};

use super::super::CELL_SIZE;
use super::tables::Table;
use super::{Grain, INSET, Part};

const C: f32 = CELL_SIZE;
/// How high the Vat's rim is, and its walls' thickness.
pub(super) const RIM: f32 = C * 0.42;
const WALL: f32 = C * 0.05;
/// Where the liquor stands in the Vat.
const LIQUOR: f32 = RIM - C * 0.06;

/// The Tannery's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let (deep, long) = (table.length, table.width);
    let oak = Material::Wood(Wood::Oak);
    let iron = Material::Stone(Stone::Slate);
    let hide = Material::Wood(Wood::Cherry);
    let (x0, x1) = (INSET, deep - INSET);
    let (z0, z1) = (INSET, 2.0 * C - INSET * 0.5);
    let mut parts = Vec::new();
    let vary = |part: Part, choice: i64| table.vary(part, choice);
    // The Vat's floor and four walls.
    let block = |low: Vec3, high: Vec3| Part::block(low, high, Grain::Up);
    parts.push(vary(
        block(Vec3::new(x0, 0.0, z0), Vec3::new(x1, WALL, z1)).made_of(oak),
        90,
    ));
    let walls = [
        (Vec3::new(x0, 0.0, z0), Vec3::new(x0 + WALL, RIM, z1)),
        (Vec3::new(x1 - WALL, 0.0, z0), Vec3::new(x1, RIM, z1)),
        (Vec3::new(x0, 0.0, z0), Vec3::new(x1, RIM, z0 + WALL)),
        (Vec3::new(x0, 0.0, z1 - WALL), Vec3::new(x1, RIM, z1)),
    ];
    for (i, (low, high)) in walls.into_iter().enumerate() {
        parts.push(vary(block(low, high).made_of(oak), 91 + i as i64));
    }
    // Two iron bands round it, a little proud of the staves.
    for y in [C * 0.08, C * 0.32] {
        let band = block(
            Vec3::new(x0 - C * 0.01, y, z0 - C * 0.01),
            Vec3::new(x1 + C * 0.01, y + C * 0.025, z1 + C * 0.01),
        );
        parts.push(band.made_of(iron).varied(0.5, false));
    }
    // The liquor, dark, and a hide's back showing in it.
    let inside = |y0: f32, y1: f32| {
        block(
            Vec3::new(x0 + WALL, y0, z0 + WALL),
            Vec3::new(x1 - WALL, y1, z1 - WALL),
        )
    };
    parts.push(
        inside(WALL, LIQUOR)
            .made_of(Material::Wood(Wood::Walnut))
            .varied(0.45, false),
    );
    let floating = block(
        Vec3::new(x0 + C * 0.2, LIQUOR, z0 + C * 0.4),
        Vec3::new(x1 - C * 0.25, LIQUOR + C * 0.01, z0 + C * 1.1),
    );
    parts.push(floating.made_of(hide).varied(0.8, false));
    // The fleshing beam in the third cell: a log on a leg at each end.
    let (b0, b1) = (2.0 * C + INSET * 0.5, long - INSET);
    let middle = deep / 2.0;
    let (low, top) = (C * 0.28, C * 0.38);
    for (i, z) in [b0 + C * 0.06, b1 - C * 0.1].into_iter().enumerate() {
        let leg = block(
            Vec3::new(middle - C * 0.03, 0.0, z),
            Vec3::new(middle + C * 0.03, low, z + C * 0.04),
        );
        parts.push(vary(leg.made_of(oak), 96 + i as i64));
    }
    let log = Part::block(
        Vec3::new(middle - C * 0.07, low, b0 + C * 0.02),
        Vec3::new(middle + C * 0.07, top, b1 - C * 0.02),
        Grain::Across,
    );
    parts.push(vary(log.made_of(oak), 98));
    // A hide over the beam, hanging down its sides.
    let over = block(
        Vec3::new(middle - C * 0.09, low - C * 0.12, b0 + C * 0.2),
        Vec3::new(middle + C * 0.09, top + C * 0.015, b0 + C * 0.55),
    );
    parts.push(over.made_of(hide).varied(1.1, false));
    // Folded hides stacked by the beam's foot.
    let stack = block(
        Vec3::new(x0 + C * 0.02, 0.0, b1 - C * 0.3),
        Vec3::new(x0 + C * 0.3, C * 0.12, b1 - C * 0.02),
    );
    parts.push(stack.made_of(hide).varied(1.2, false));
    parts
}

#[cfg(test)]
mod tests;
