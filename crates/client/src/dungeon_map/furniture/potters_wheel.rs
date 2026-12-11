//! The Potter's Wheel (`Craft::PottersWheel`, glass and pottery plan PR 5):
//! wooden, 1 × 1, a kick wheel. Two rails on the floor under a frame of
//! four posts; low down the heavy stone flywheel the potter kicks round, an
//! iron shaft rising from it to the wheel head, a pot being thrown on that;
//! a seat board at the back, by the wall; and a board either side of the
//! wheel at the frame's top, the Wedging Wire on the left one and the
//! Turning Tool and Glaze Mop on the right (`tool_place`). Round things are
//! crossed boxes, as the Lapidary Wheel's are.

use bevy::prelude::*;
use shared::crafting_bench::POTTERS_WHEEL_TOOLS;
use shared::furniture::{Material, Piece, Stone};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::frame::Frame;
use super::hearth::Shape;
use super::tables::Table;
use super::{Grain, Part};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// How high the side boards' tops are, where the tools lie.
pub(super) const BOARD_TOP: f32 = C * 0.36;
const BOARD: f32 = C * 0.04;
/// How high the wheel head's top is, where the pot is thrown.
pub(super) const HEAD_TOP: f32 = C * 0.43;
/// Where across the depth the wheel turns.
const WHEEL: f32 = 0.6;

/// A wooden board or post from back `t0` to front `t1`, `y0` to `y1`,
/// along `z0` to `z1`, its grain running `grain`.
fn wood(shape: &Shape, t: (f32, f32), y: (f32, f32), z: (f32, f32), grain: Grain) -> Part {
    Part {
        grain,
        ..shape.block(t, y, z)
    }
}

/// The Potter's Wheel's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let shape = Shape::of(piece);
    let stone = Material::Stone(Stone::Granite);
    let iron = Material::Stone(Stone::Slate);
    let clay = Material::Stone(Stone::Sandstone);
    let mut parts = Vec::new();
    // The rails on the floor and the four posts at the boards' corners.
    let sides = [(C * 0.05, C * 0.31), (C * 0.69, C * 0.95)];
    for (z0, z1) in sides {
        let middle = (z0 + z1) / 2.0;
        let rail = (middle - C * 0.03, middle + C * 0.03);
        parts.push(wood(
            &shape,
            (0.0, 1.0),
            (0.0, C * 0.06),
            rail,
            Grain::Along,
        ));
        for t in [(0.3, 0.37), (0.93, 1.0)] {
            parts.push(wood(
                &shape,
                t,
                (C * 0.06, BOARD_TOP - BOARD),
                rail,
                Grain::Up,
            ));
        }
        // The board over them, the tools' place.
        let board = (BOARD_TOP - BOARD, BOARD_TOP);
        parts.push(wood(&shape, (0.3, 1.0), board, (z0, z1), Grain::Along));
    }
    // The flywheel low down, the shaft, the wheel head, and the pot.
    let round = |half: f32, y: (f32, f32)| {
        super::glass_furnace::stone_round(&shape, (WHEEL, C * 0.5), half, y)
    };
    parts.extend(round(C * 0.26, (C * 0.04, C * 0.11)).map(|part| part.made_of(stone)));
    parts.extend(round(C * 0.02, (C * 0.11, HEAD_TOP - C * 0.03)).map(|part| part.made_of(iron)));
    parts.extend(
        round(C * 0.14, (HEAD_TOP - C * 0.03, HEAD_TOP)).map(|part| Part {
            grain: Grain::Across,
            ..part
        }),
    );
    let wet = |part: Part| part.made_of(clay).varied(0.6, false);
    parts.extend(round(C * 0.07, (HEAD_TOP, HEAD_TOP + C * 0.1)).map(wet));
    parts.extend(round(C * 0.045, (HEAD_TOP + C * 0.1, HEAD_TOP + C * 0.15)).map(wet));
    // The seat at the back, on two legs.
    for z in [(C * 0.28, C * 0.34), (C * 0.66, C * 0.72)] {
        parts.push(wood(&shape, (0.05, 0.15), (0.0, C * 0.42), z, Grain::Up));
    }
    let seat = (C * 0.42, C * 0.46);
    parts.push(wood(
        &shape,
        (0.0, 0.22),
        seat,
        (C * 0.25, C * 0.75),
        Grain::Across,
    ));
    let table = Table::of(piece);
    let varied = parts.into_iter().enumerate().map(|(i, part)| {
        let shade = part.shade;
        let part = table.vary(part, 150 + i as i64);
        Part {
            shade: part.shade * shade,
            ..part
        }
    });
    varied.collect()
}

/// Where a tool of `kind` lies on the Potter's Wheel `piece` in its frame
/// (on flat floor), and its room, or `None` for a kind it never holds: the
/// Wedging Wire on the left board, the Turning Tool and Glaze Mop on the
/// right one, one behind the other and a little apart.
pub(super) fn tool_place(piece: &Piece, kind: ItemKind) -> Option<(Vec3, f32)> {
    if !POTTERS_WHEEL_TOOLS.contains(&kind) {
        return None;
    }
    let shape = Shape::of(piece);
    let (t, z) = match kind {
        ItemKind::WedgingWire => (0.62, C * 0.18),
        ItemKind::TurningTool => (0.48, C * 0.77),
        _ => (0.8, C * 0.87),
    };
    Some((Vec3::new(shape.depth(t), BOARD_TOP, z), C * 0.26))
}

/// The same in the world (on flat floor).
pub(super) fn tool_spot(piece: &Piece, origin: DrawOrigin, kind: ItemKind) -> Option<(Vec3, f32)> {
    let (local, room) = tool_place(piece, kind)?;
    Some((Frame::of(piece, origin).place(local), room))
}

#[cfg(test)]
mod tests;
