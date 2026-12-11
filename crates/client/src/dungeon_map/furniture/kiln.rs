//! The Kiln (`Craft::Kiln`, glass and pottery plan PR 5): stone, 1 × 2, on
//! a low plinth. Its first cell is a bottle kiln: a wide round chamber, a
//! shoulder and a narrow neck rising to a lipped chimney, a firebox mouth
//! at the front (two jambs and a lintel round a dark opening) where a lit
//! one's flames burn (`fire_spot`). Its second cell holds a few fired pots
//! stacked beside it: a jar on a jar, a pile of bowls and a tall jar. It
//! holds no tools: its firing is its own. Round things are crossed boxes.

use bevy::prelude::*;
use shared::furniture::{Material, Piece, Stone};

use super::super::CELL_SIZE;
use super::frame::Frame;
use super::glass_furnace::stone_round;
use super::hearth::Shape;
use super::tables::Table;
use super::{INSET, Part};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// The plinth both cells stand on.
const PLINTH: f32 = C * 0.03;
/// Where across the depth the chamber's front is, and the mouth's.
const CHAMBER_FRONT: f32 = 0.92;
/// How high the firebox mouth's opening is.
pub(super) const MOUTH_TOP: f32 = C * 0.22;
/// How tall the kiln stands, to the top of its chimney's lip.
pub(super) const TOP: f32 = C * 1.2;

/// The Kiln's parts, every one varied as stone is (the opening and the
/// pots keep their own shade on top).
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let shape = Shape::of(piece);
    let middle = (0.5, C * 0.5);
    let mut parts = vec![shape.block((0.0, 1.0), (0.0, PLINTH), (INSET, shape.length - INSET))];
    // The bottle: chamber, shoulder, neck and the chimney's lip.
    parts.extend(stone_round(&shape, middle, C * 0.36, (PLINTH, C * 0.5)));
    parts.extend(stone_round(&shape, middle, C * 0.28, (C * 0.5, C * 0.66)));
    parts.extend(stone_round(&shape, middle, C * 0.15, (C * 0.66, C * 1.12)));
    parts.extend(stone_round(&shape, middle, C * 0.18, (C * 1.12, TOP)));
    // The firebox mouth: a dark opening between jambs under a lintel.
    let front = (CHAMBER_FRONT - 0.02, 1.0);
    let opening = Material::Stone(Stone::Slate);
    let back = shape.block(
        (CHAMBER_FRONT - 0.02, CHAMBER_FRONT + 0.02),
        (PLINTH, MOUTH_TOP),
        (C * 0.38, C * 0.62),
    );
    parts.push(back.made_of(opening).varied(0.2, false));
    for z in [(C * 0.3, C * 0.38), (C * 0.62, C * 0.7)] {
        parts.push(
            shape
                .block(front, (PLINTH, MOUTH_TOP), z)
                .varied(0.85, false),
        );
    }
    let lintel = shape.block(front, (MOUTH_TOP, C * 0.3), (C * 0.3, C * 0.7));
    parts.push(lintel.varied(0.85, false));
    // Pots stacked beside it: a jar on a jar, a pile of bowls, a tall jar.
    let fired = |part: Part| {
        part.made_of(Material::Stone(Stone::Sandstone))
            .varied(0.8, false)
    };
    // Each pot: where it stands (across the depth, along the wall), its
    // half width and its foot and top, in cells.
    let bowl = |n: f32, half: f32| ((0.72, 1.55), half, (n * 0.05, n * 0.05 + 0.05));
    let pots = [
        ((0.3, 1.32), 0.12, (0.0, 0.2)),
        ((0.3, 1.32), 0.09, (0.2, 0.34)),
        bowl(0.0, 0.14),
        bowl(1.0, 0.13),
        bowl(2.0, 0.12),
        ((0.3, 1.75), 0.1, (0.0, 0.3)),
    ];
    for ((t, z), half, (low, high)) in pots {
        let y = (PLINTH + low * C, PLINTH + high * C);
        parts.extend(stone_round(&shape, (t, z * C), half * C, y).map(fired));
    }
    let table = Table::of(piece);
    let varied = parts.into_iter().enumerate().map(|(i, part)| {
        let shade = part.shade;
        let part = table.vary(part, 130 + i as i64);
        Part {
            shade: part.shade * shade,
            ..part
        }
    });
    varied.collect()
}

/// Where a lit Kiln's flames stand in its frame: in its firebox mouth.
pub(super) fn fire_place(piece: &Piece) -> Vec3 {
    let shape = Shape::of(piece);
    Vec3::new(shape.depth(CHAMBER_FRONT + 0.05), PLINTH, C * 0.5)
}

/// The same in the world (on flat floor).
pub(super) fn fire_spot(piece: &Piece, origin: DrawOrigin) -> Vec3 {
    Frame::of(piece, origin).place(fire_place(piece))
}

#[cfg(test)]
mod tests;
