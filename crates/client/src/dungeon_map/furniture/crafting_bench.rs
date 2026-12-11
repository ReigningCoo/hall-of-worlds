//! Crafting benches (`Furniture::CraftingBench`, crafting benches plan PR 3):
//! a joined table with a second layer raised over its rear third, the side
//! by the wall behind it, and where each of its tools stands: tall ones on
//! that shelf, the rest on the table in front of it. Hearths are drawn by
//! `hearth.rs`, the Workbench by `workbench.rs`, the Forge by `forge.rs`,
//! the Leatherworker's Bench by `leather_bench.rs`, the Tannery by
//! `tannery.rs`, the Spinning Wheel by `spinning_wheel.rs`, the Loom by
//! `loom.rs`, the Tailor's Table by `tailor_table.rs`, the Jeweller's Bench
//! by `jewellers_bench.rs`, the Lapidary Wheel by `lapidary_wheel.rs`, the
//! Glass Furnace by `glass_furnace.rs`, the Potter's Wheel by
//! `potters_wheel.rs`, the Kiln by `kiln.rs`.

use bevy::prelude::*;
use shared::crafting_bench::Craft;
use shared::door::Side;
use shared::furniture::{Furniture, Piece};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::frame::Frame;
use super::tables::Table;
use super::{Grain, INSET, Part, TABLE_TOP, wooden_tables};
use crate::common::DrawOrigin;

/// How high the shelf's top is, and how thick.
const SHELF_TOP: f32 = TABLE_TOP + CELL_SIZE * 0.24;
const SHELF_THICKNESS: f32 = CELL_SIZE * 0.04;
/// How thick the boards holding the shelf up are.
const END_BOARD: f32 = CELL_SIZE * 0.04;

/// Tools that stand on the shelf; the rest stand in front of it.
const TALL: [ItemKind; 3] = [ItemKind::Retort, ItemKind::Alembic, ItemKind::Pelican];
const LOW: [ItemKind; 3] = [ItemKind::MortarAndPestle, ItemKind::Cupel, ItemKind::Filter];

/// A bench's parts (a hearth's are `hearth.rs`'s), or `None` for anything
/// else.
pub(super) fn parts(piece: &Piece) -> Option<Vec<Part>> {
    let Furniture::CraftingBench { craft } = piece.furniture else {
        return None;
    };
    if craft == Craft::Forge {
        return Some(super::forge::parts(piece));
    }
    if craft.is_hearth() {
        return super::hearth::parts(piece);
    }
    if craft == Craft::Workbench {
        return Some(super::workbench::parts(piece));
    }
    if craft == Craft::LeatherBench {
        return Some(super::leather_bench::parts(piece));
    }
    match craft {
        Craft::Tannery => return Some(super::tannery::parts(piece)),
        Craft::SpinningWheel => return Some(super::spinning_wheel::parts(piece)),
        Craft::Loom => return Some(super::loom::parts(piece)),
        Craft::TailorTable => return Some(super::tailor_table::parts(piece)),
        Craft::JewellersBench => return Some(super::jewellers_bench::parts(piece)),
        Craft::LapidaryWheel => return Some(super::lapidary_wheel::parts(piece)),
        Craft::GlassFurnace => return Some(super::glass_furnace::parts(piece)),
        Craft::PottersWheel => return Some(super::potters_wheel::parts(piece)),
        Craft::Kiln => return Some(super::kiln::parts(piece)),
        _ => {}
    }
    let table = Table::of(piece);
    let mut parts = wooden_tables::joined(&table);
    let (back, front) = shelf_band(piece, table.length);
    let (near, far) = (INSET, table.width - INSET);
    let shelf = Part::block(
        Vec3::new(back, SHELF_TOP - SHELF_THICKNESS, near),
        Vec3::new(front, SHELF_TOP, far),
        Grain::Across,
    );
    parts.push(table.vary(shelf, 60));
    // A board under each end of it, and one in the middle of a long one.
    let under = SHELF_TOP - SHELF_THICKNESS;
    let mut boards = vec![near, far - END_BOARD];
    if table.width > CELL_SIZE * 1.5 {
        boards.push((table.width - END_BOARD) / 2.0);
    }
    for (i, z) in boards.into_iter().enumerate() {
        let board = Part::block(
            Vec3::new(back, TABLE_TOP, z),
            Vec3::new(front, under, z + END_BOARD),
            Grain::Up,
        );
        parts.push(table.vary(board, 61 + i as i64));
    }
    Some(parts)
}

/// Its parts as plain boxes in the world (on flat ground: the caller raises
/// them with the ground), lowest corner first, for Create Crafting Bench's
/// ghost; nothing for anything else.
pub(in crate::dungeon_map) fn ghost_boxes(piece: &Piece, origin: DrawOrigin) -> Vec<(Vec3, Vec3)> {
    let frame = Frame::of(piece, origin);
    let boxes = parts(piece).unwrap_or_default().into_iter().map(|part| {
        let (a, b) = (frame.place(part.low), frame.place(part.high));
        (a.min(b), a.max(b))
    });
    boxes.collect()
}

/// Where across its depth the shelf lies: its rear third, by the wall behind
/// (a bench faces away from it, `Piece::facing`), within the top's inset.
pub(super) fn shelf_band(piece: &Piece, depth: f32) -> (f32, f32) {
    let third = (depth - 2.0 * INSET) / 3.0;
    match piece.facing {
        // Its frame runs east or south from the wall's side.
        Side::East | Side::South => (INSET, INSET + third),
        Side::West | Side::North => (depth - INSET - third, depth - INSET),
    }
}

/// Where a tool of `kind` stands on the bench `piece` in the world (on the
/// level's flat floor: the caller raises it with the ground), and how much
/// room it has across the ground, or `None` for a kind it never shows.
pub(in crate::dungeon_map) fn tool_spot(
    piece: &Piece,
    origin: DrawOrigin,
    kind: ItemKind,
) -> Option<(Vec3, f32)> {
    if let Some((local, room)) = super::hearth::tool_place(piece, kind) {
        return Some((Frame::of(piece, origin).place(local), room));
    }
    if matches!(
        piece.furniture,
        Furniture::CraftingBench {
            craft: Craft::Forge
        }
    ) {
        let (local, room) = super::forge::tool_place(piece, kind)?;
        return Some((Frame::of(piece, origin).place(local), room));
    }
    if matches!(
        piece.furniture,
        Furniture::CraftingBench {
            craft: Craft::Workbench
        }
    ) {
        return super::workbench::tool_spot(piece, origin, kind);
    }
    if matches!(
        piece.furniture,
        Furniture::CraftingBench {
            craft: Craft::LeatherBench
        }
    ) {
        return super::leather_bench::tool_spot(piece, origin, kind);
    }
    match piece.furniture {
        Furniture::CraftingBench {
            craft: Craft::SpinningWheel,
        } => return super::spinning_wheel::tool_spot(piece, origin, kind),
        Furniture::CraftingBench {
            craft: Craft::TailorTable,
        } => return super::tailor_table::tool_spot(piece, origin, kind),
        Furniture::CraftingBench {
            craft: Craft::JewellersBench,
        } => return super::jewellers_bench::tool_spot(piece, origin, kind),
        Furniture::CraftingBench {
            craft: Craft::GlassFurnace,
        } => {
            let (local, room) = super::glass_furnace::tool_place(piece, kind)?;
            return Some((Frame::of(piece, origin).place(local), room));
        }
        Furniture::CraftingBench {
            craft: Craft::PottersWheel,
        } => return super::potters_wheel::tool_spot(piece, origin, kind),
        Furniture::CraftingBench {
            craft: Craft::Loom | Craft::Kiln,
        } => return None,
        _ => {}
    }
    let table = Table::of(piece);
    let (back, front) = shelf_band(piece, table.length);
    let (place, depth, height) = match TALL.iter().position(|&tall| tall == kind) {
        Some(place) => (place, (back + front) / 2.0, SHELF_TOP),
        None => {
            let place = LOW.iter().position(|&low| low == kind)?;
            // The middle of the rest of the top.
            let (from, to) = match back < table.length / 2.0 {
                true => (front, table.length - INSET),
                false => (INSET, back),
            };
            (place, (from + to) / 2.0, TABLE_TOP)
        }
    };
    let along = table.width * (1.0 + 2.0 * place as f32) / 6.0;
    let room = (table.width / 3.0).min(front - back + CELL_SIZE * 0.08);
    let frame = Frame::of(piece, origin);
    Some((frame.place(Vec3::new(depth, height, along)), room))
}

#[cfg(test)]
mod tests;
