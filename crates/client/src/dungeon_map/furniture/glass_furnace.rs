//! The Glass Furnace (`Craft::GlassFurnace`, glass and pottery plan PR 5):
//! stone, 1 × 3, on a low plinth. Its first cell is the furnace, a round
//! beehive of three narrowing tiers and a short crown, the upper tiers set
//! back to leave a ledge at the front under its glory hole, where a lit
//! one's flames burn (`fire_spot`), two smaller dark holes beside it. Its
//! second cell is the marver, a stone block with an iron slab on top,
//! the Jacks lying on it and a spare Glass Pot on the floor behind it. Its
//! third is the lehr, a long low oven with a dark mouth at the front and a
//! flue at the back, the Blowing Iron and Pontil resting on its warm roof
//! (`tool_place`). Round things are crossed boxes, as the Lapidary
//! Wheel's are.

use bevy::prelude::*;
use shared::crafting_bench::GLASS_FURNACE_TOOLS;
use shared::furniture::{Material, Piece, Stone};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::frame::Frame;
use super::hearth::Shape;
use super::tables::Table;
use super::{Grain, INSET, Part};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// The plinth all three cells stand on.
const PLINTH: f32 = C * 0.03;
/// How high the furnace's ledge is, where the glory hole's fire burns.
pub(super) const LEDGE: f32 = C * 0.32;
/// How far forward of the furnace's middle the fire burns.
const FIRE_FORWARD: f32 = C * 0.31;
/// How high the marver's iron top and the lehr's roof are.
pub(super) const MARVER_TOP: f32 = C * 0.38;
pub(super) const LEHR_TOP: f32 = C * 0.42;

/// A share of the depth (`Shape::depth`'s `t`) this far forward of `t`.
fn forward(t: f32, by: f32) -> f32 {
    t + by / (C - 2.0 * INSET)
}

/// Something round of stone standing at `t` across the depth and `z` along
/// the wall, `half` wide, from `low` to `high`: crossed boxes, layered.
pub(super) fn stone_round(
    shape: &Shape,
    (t, z): (f32, f32),
    half: f32,
    y: (f32, f32),
) -> [Part; 2] {
    let middle = Vec3::new(shape.depth(t), 0.0, z);
    super::lapidary_wheel::round(middle, half, y.0, y.1).map(|part| Part {
        grain: Grain::Up,
        ..part
    })
}

/// The Glass Furnace's parts, every one varied as stone is (iron and the
/// dark holes keep their own shade on top).
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let shape = Shape::of(piece);
    let iron = Material::Stone(Stone::Slate);
    let dark = |part: Part| part.made_of(iron).varied(0.25, false);
    let mut parts = vec![shape.block((0.0, 1.0), (0.0, PLINTH), (INSET, shape.length - INSET))];
    // The beehive: a wide drum, then tiers set back from the front ledge.
    let set_back = forward(0.5, -C * 0.1);
    parts.extend(stone_round(
        &shape,
        (0.5, C * 0.5),
        C * 0.42,
        (PLINTH, LEDGE),
    ));
    parts.extend(stone_round(
        &shape,
        (set_back, C * 0.5),
        C * 0.3,
        (LEDGE, C * 0.58),
    ));
    parts.extend(stone_round(
        &shape,
        (set_back, C * 0.5),
        C * 0.2,
        (C * 0.58, C * 0.72),
    ));
    parts.extend(stone_round(
        &shape,
        (set_back, C * 0.5),
        C * 0.07,
        (C * 0.72, C * 0.95),
    ));
    // The glory hole on the front of the second tier, and one either side.
    let face = forward(set_back, C * 0.3);
    let hole = (face - 0.01, face + 0.02);
    parts.push(dark(shape.block(
        hole,
        (LEDGE + C * 0.02, C * 0.5),
        (C * 0.41, C * 0.59),
    )));
    // (Off the middle the tier is only its narrower box, as deep as this.)
    let side = forward(set_back, C * 0.12);
    for z in [(C * 0.22, C * 0.3), (C * 0.7, C * 0.78)] {
        parts.push(dark(shape.block(
            (side, side + 0.025),
            (C * 0.4, C * 0.48),
            z,
        )));
    }
    // The marver: a stone block with an iron slab on top.
    parts.push(shape.block(
        (0.45, 0.95),
        (PLINTH, MARVER_TOP - C * 0.02),
        (C * 1.15, C * 1.85),
    ));
    let slab = shape.block(
        (0.47, 0.93),
        (MARVER_TOP - C * 0.02, MARVER_TOP),
        (C * 1.17, C * 1.83),
    );
    parts.push(slab.made_of(iron).varied(0.55, false));
    // The lehr: a long low oven, its vaulted roof, its mouth and its flue.
    parts.push(shape.block((0.02, 0.8), (PLINTH, C * 0.36), (C * 2.05, C * 2.93)));
    parts.push(shape.block((0.02, 0.8), (C * 0.36, LEHR_TOP), (C * 2.12, C * 2.86)));
    parts.push(dark(shape.block(
        (0.79, 0.82),
        (C * 0.08, C * 0.28),
        (C * 2.3, C * 2.68),
    )));
    parts.push(shape.block((0.05, 0.2), (LEHR_TOP, C * 0.62), (C * 2.42, C * 2.56)));
    let table = Table::of(piece);
    let varied = parts.into_iter().enumerate().map(|(i, part)| {
        let shade = part.shade;
        let part = table.vary(part, 110 + i as i64);
        Part {
            shade: part.shade * shade,
            ..part
        }
    });
    varied.collect()
}

/// Where a tool of `kind` stands on the Glass Furnace `piece` in its frame
/// (on flat floor), and its room, or `None` for a kind it never holds: the
/// Glass Pot on the floor behind the marver, the Jacks on the marver, the
/// Blowing Iron and Pontil on the lehr's roof.
pub(super) fn tool_place(piece: &Piece, kind: ItemKind) -> Option<(Vec3, f32)> {
    if !GLASS_FURNACE_TOOLS.contains(&kind) {
        return None;
    }
    let shape = Shape::of(piece);
    let (t, y, z, room) = match kind {
        ItemKind::GlassPot => (0.2, PLINTH, C * 1.5, C * 0.3),
        ItemKind::Jacks => (0.7, MARVER_TOP, C * 1.5, C * 0.34),
        ItemKind::BlowingIron => (0.5, LEHR_TOP, C * 2.25, C * 0.3),
        _ => (0.5, LEHR_TOP, C * 2.72, C * 0.3),
    };
    Some((Vec3::new(shape.depth(t), y, z), room))
}

/// Where a lit furnace's flames stand in its frame: on the ledge, at the
/// glory hole.
pub(super) fn fire_place(piece: &Piece) -> Vec3 {
    let shape = Shape::of(piece);
    Vec3::new(shape.depth(forward(0.5, FIRE_FORWARD)), LEDGE, C * 0.5)
}

/// The same in the world (on flat floor).
pub(super) fn fire_spot(piece: &Piece, origin: DrawOrigin) -> Vec3 {
    Frame::of(piece, origin).place(fire_place(piece))
}

#[cfg(test)]
mod tests;
