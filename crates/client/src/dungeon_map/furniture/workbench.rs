//! The Workbench (`Craft::Workbench`, woodwork plan PR 5): a joined bench
//! with its own Lathe along its back third (the side by the wall): a bed of
//! two rails, a headstock and a tailstock with a piece being turned between
//! them and a tool rest before it; a vice at the front of one end; and its
//! tools lying on the top in front, each in its own sixth along the bench.

use bevy::prelude::*;
use shared::crafting_bench::WORKBENCH_TOOLS;
use shared::furniture::Piece;
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::crafting_bench::shelf_band;
use super::frame::Frame;
use super::tables::Table;
use super::{Grain, INSET, Part, TABLE_TOP, wooden_tables};
use crate::common::DrawOrigin;

/// How high the lathe's centres are over the top, and its stocks' tops.
const CENTRES: f32 = TABLE_TOP + CELL_SIZE * 0.13;
const HEADSTOCK_TOP: f32 = TABLE_TOP + CELL_SIZE * 0.2;
const TAILSTOCK_TOP: f32 = TABLE_TOP + CELL_SIZE * 0.17;

/// The Workbench's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let mut parts = wooden_tables::joined(&table);
    let (back, front) = shelf_band(piece, table.length);
    let (near, far) = (
        INSET + CELL_SIZE * 0.04,
        table.width - INSET - CELL_SIZE * 0.04,
    );
    let middle = (back + front) / 2.0;
    let half = CELL_SIZE * 0.025;
    let mut add = |part: Part, choice: i64| parts.push(table.vary(part, choice));
    // The bed: two rails along it, a little apart.
    for (i, x) in [middle - CELL_SIZE * 0.045, middle + CELL_SIZE * 0.045]
        .into_iter()
        .enumerate()
    {
        let rail = Part::block(
            Vec3::new(x - half, TABLE_TOP, near),
            Vec3::new(x + half, TABLE_TOP + CELL_SIZE * 0.05, far),
            Grain::Across,
        );
        add(rail, 70 + i as i64);
    }
    // The headstock at the near end, the tailstock at the far one.
    let stock = |from: f32, to: f32, top: f32| {
        Part::block(
            Vec3::new(back, TABLE_TOP, from),
            Vec3::new(front, top, to),
            Grain::Up,
        )
    };
    add(stock(near, near + CELL_SIZE * 0.14, HEADSTOCK_TOP), 72);
    add(stock(far - CELL_SIZE * 0.1, far, TAILSTOCK_TOP), 73);
    // The piece between the centres, thicker in its middle.
    let work = |from: f32, to: f32, thick: f32| {
        Part::block(
            Vec3::new(middle - thick, CENTRES - thick, from),
            Vec3::new(middle + thick, CENTRES + thick, to),
            Grain::Across,
        )
    };
    let (start, end) = (near + CELL_SIZE * 0.14, far - CELL_SIZE * 0.1);
    add(work(start, end, CELL_SIZE * 0.025), 74);
    let length = end - start;
    add(
        work(start + length * 0.3, end - length * 0.3, CELL_SIZE * 0.045),
        75,
    );
    // The tool rest before the piece, on a post.
    // The band's side towards the bench's front (away from the wall).
    let rest_x = match back < table.length / 2.0 {
        true => front - half,
        false => back + half,
    };
    let rest = Part::block(
        Vec3::new(
            rest_x - half * 0.6,
            CENTRES - CELL_SIZE * 0.06,
            start + length * 0.2,
        ),
        Vec3::new(
            rest_x + half * 0.6,
            CENTRES - CELL_SIZE * 0.035,
            end - length * 0.2,
        ),
        Grain::Across,
    );
    add(rest, 76);
    // A vice: a jaw at the front of the near end, its screw's block under.
    let edge = match back < table.length / 2.0 {
        true => table.length - INSET,
        false => INSET,
    };
    let inward = if edge > table.length / 2.0 { -1.0 } else { 1.0 };
    let jaw = Part::block(
        Vec3::new(edge, TABLE_TOP - CELL_SIZE * 0.16, near),
        Vec3::new(
            edge + inward * CELL_SIZE * 0.05,
            TABLE_TOP + CELL_SIZE * 0.03,
            near + CELL_SIZE * 0.22,
        ),
        Grain::Up,
    );
    add(jaw, 77);
    parts
}

/// Where a tool of `kind` lies on the Workbench `piece` in the world (on the
/// level's flat floor), and its room along the bench, or `None` for a kind
/// it never holds: each in its own sixth along the front of the top.
pub(super) fn tool_spot(piece: &Piece, origin: DrawOrigin, kind: ItemKind) -> Option<(Vec3, f32)> {
    let place = WORKBENCH_TOOLS.iter().position(|&tool| tool == kind)?;
    let table = Table::of(piece);
    let (back, front) = shelf_band(piece, table.length);
    let (from, to) = match back < table.length / 2.0 {
        true => (front, table.length - INSET),
        false => (INSET, back),
    };
    let count = WORKBENCH_TOOLS.len() as f32;
    let along = table.width * (1.0 + 2.0 * place as f32) / (2.0 * count);
    let room = table.width / count;
    let at = Vec3::new((from + to) / 2.0, TABLE_TOP, along);
    Some((Frame::of(piece, origin).place(at), room))
}

#[cfg(test)]
mod tests;
