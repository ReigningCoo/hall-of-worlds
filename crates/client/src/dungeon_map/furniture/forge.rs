//! The Forge (`Craft::Forge`, smithing plan PR 10): stone, 1 × 2, on a low
//! plinth. Its first cell is the hearth: a raised stone bed with a bed of
//! coals on top, a hood and chimney rising from its back, and the bellows on
//! a wooden stand at its outer end, their iron nozzle into the fire. Its
//! second cell is the working floor: a wooden stump the Anvil stands on at
//! the front, the Slack Tub beside it and the Grindstone in the far back
//! corner (`tool_place`). Flames in a lit one stand on the coals (`fire_spot`).

use bevy::prelude::*;
use shared::crafting_bench::FORGE_TOOLS;
use shared::furniture::{Material, Piece, Stone, Wood};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::frame::Frame;
use super::hearth::Shape;
use super::tables::Table;
use super::{INSET, Part};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// The plinth both cells stand on.
const PLINTH: f32 = C * 0.03;
/// How high the hearth's bed is, where the fire burns.
pub(super) const BED: f32 = C * 0.42;
/// Where along the wall the hearth starts (the bellows stand before it).
const HEARTH_FROM: f32 = C * 0.3;
/// How high the stump's top is, where the Anvil stands.
pub(super) const STUMP_TOP: f32 = C * 0.24;
/// How dark the coals and the iron nozzle are.
const COALS: f32 = 0.3;

/// The Forge's parts, every one varied as stone is (wood and coals keep
/// their own shade on top).
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let shape = Shape::of(piece);
    let end = shape.length - INSET;
    let oak = Material::Wood(Wood::Oak);
    let leather = Material::Wood(Wood::Walnut);
    let iron = Material::Stone(Stone::Slate);
    let mut parts = vec![
        shape.block((0.0, 1.0), (0.0, PLINTH), (INSET, end)),
        // The hearth's bed, and its coals in a hollow on top.
        shape.block((0.0, 0.85), (PLINTH, BED), (HEARTH_FROM, C - INSET)),
        shape
            .block((0.35, 0.75), (BED, BED + C * 0.02), (C * 0.45, C * 0.8))
            .made_of(iron)
            .varied(COALS, false),
        // The hood over the back of the fire, and its chimney.
        shape.block((0.0, 0.4), (BED, C * 0.6), (HEARTH_FROM, C - INSET)),
        shape.block((0.0, 0.5), (C * 0.6, C * 0.75), (HEARTH_FROM, C - INSET)),
        shape.block((0.0, 0.3), (C * 0.75, C * 1.25), (C * 0.42, C * 0.83)),
    ];
    // The bellows: a stand, a board under and over a leather body, a handle
    // rising at the back, and the iron nozzle into the hearth's side.
    let (near, far) = (INSET + C * 0.02, HEARTH_FROM - C * 0.02);
    parts.push(
        shape
            .block(
                (0.4, 0.6),
                (PLINTH, C * 0.3),
                (near + C * 0.04, far - C * 0.04),
            )
            .made_of(oak),
    );
    parts.push(
        shape
            .block((0.1, 0.85), (C * 0.3, C * 0.32), (near, far))
            .made_of(oak),
    );
    parts.push(
        shape
            .block(
                (0.15, 0.8),
                (C * 0.32, C * 0.4),
                (near + C * 0.01, far - C * 0.01),
            )
            .made_of(leather)
            .varied(0.7, false),
    );
    parts.push(
        shape
            .block((0.1, 0.85), (C * 0.4, C * 0.42), (near, far))
            .made_of(oak),
    );
    parts.push(
        shape
            .block((0.08, 0.14), (C * 0.42, C * 0.6), (C * 0.14, C * 0.18))
            .made_of(oak),
    );
    parts.push(
        shape
            .block(
                (0.42, 0.52),
                (C * 0.34, C * 0.38),
                (far, HEARTH_FROM + C * 0.03),
            )
            .made_of(iron)
            .varied(COALS, false),
    );
    // The stump the Anvil stands on.
    let (z, half) = (C * 1.32, C * 0.1);
    parts.push(
        shape
            .block((0.55, 0.85), (PLINTH, STUMP_TOP), (z - half, z + half))
            .made_of(oak),
    );
    let table = Table::of(piece);
    let varied = parts.into_iter().enumerate().map(|(i, part)| {
        let shade = part.shade;
        let part = table.vary(part, 90 + i as i64);
        Part {
            shade: part.shade * shade,
            ..part
        }
    });
    varied.collect()
}

/// Where a tool of `kind` stands on the Forge `piece` in its frame (on
/// flat floor), and its room, or `None` for a kind it never holds: the
/// Anvil on its stump, the Slack Tub beside it, the Grindstone behind.
pub(super) fn tool_place(piece: &Piece, kind: ItemKind) -> Option<(Vec3, f32)> {
    if !FORGE_TOOLS.contains(&kind) {
        return None;
    }
    let shape = Shape::of(piece);
    let (t, y, z) = match kind {
        ItemKind::Anvil => (0.7, STUMP_TOP, C * 1.32),
        ItemKind::Grindstone => (0.25, PLINTH, C * 1.72),
        _ => (0.72, PLINTH, C * 1.76),
    };
    Some((Vec3::new(shape.depth(t), y, z), C * 0.34))
}

/// Where a lit Forge's flames stand in its frame: on the coals.
pub(super) fn fire_place(piece: &Piece) -> Vec3 {
    let shape = Shape::of(piece);
    Vec3::new(shape.depth(0.55), BED, C * 0.62)
}

/// The same in the world (on flat floor).
pub(super) fn fire_spot(piece: &Piece, origin: DrawOrigin) -> Vec3 {
    Frame::of(piece, origin).place(fire_place(piece))
}

#[cfg(test)]
mod tests;
