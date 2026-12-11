//! The Jeweller's Bench (`Craft::JewellersBench`, jewellery plan PR 5):
//! a joined bench, 1 × 2. In the back of its first cell (by the wall) stands
//! a small brick charcoal furnace with a bed of coals and a short flue, where
//! a lit one's flames burn (`fire_spot`); the Crucible stands beside it and
//! the Draw Plate behind the second cell. At the front of the second cell the
//! bench pin juts out over the edge, a leather skin slung under the top to
//! catch the filings, and the five small tools lie along the front of the
//! top (`tool_spot`).

use bevy::prelude::*;
use shared::crafting_bench::JEWELLERS_BENCH_TOOLS;
use shared::furniture::{Material, Piece, Stone, Wood};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::crafting_bench::shelf_band;
use super::frame::Frame;
use super::tables::Table;
use super::{Grain, INSET, Part, TABLE_TOP, wooden_tables};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// How high the furnace's coals are over the top.
pub(super) const COALS_TOP: f32 = TABLE_TOP + C * 0.17;
/// Where along the bench the furnace lies.
const FURNACE: (f32, f32) = (INSET + C * 0.06, C * 0.6);
/// Where along the bench the bench pin lies, and how far it juts past the
/// top.
const PIN: (f32, f32) = (C * 1.5, C * 1.68);
const PIN_OUT: f32 = C * 0.14;
/// Where along the front the small tools lie: up to the bench pin.
const SMALL_TO: f32 = C * 1.42;

/// Which end of the depth is the front (away from the wall), and the band
/// in front of the back one: (back band, front band, front edge).
fn bands(piece: &Piece, depth: f32) -> ((f32, f32), (f32, f32), f32) {
    let (back, front) = shelf_band(piece, depth);
    if back < depth / 2.0 {
        ((back, front), (front, depth - INSET), depth)
    } else {
        ((back, front), (INSET, back), 0.0)
    }
}

/// The Jeweller's Bench's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let mut parts = wooden_tables::joined(&table);
    let ((back, front), (near, far), edge) = bands(piece, table.length);
    let brick = Material::Stone(Stone::Sandstone);
    let coals = Material::Stone(Stone::Slate);
    let leather = Material::Wood(Wood::Cherry);
    let mut add = |part: Part, choice: i64| parts.push(table.vary(part, choice));
    // The furnace: a brick box, its coals sunk in the top, a flue behind.
    let (z0, z1) = FURNACE;
    let body = Part::block(
        Vec3::new(back, TABLE_TOP, z0),
        Vec3::new(front, COALS_TOP, z1),
        Grain::Up,
    );
    add(body.made_of(brick).varied(0.6, false), 70);
    let inset = C * 0.03;
    let bed = Part::block(
        Vec3::new(back + inset, COALS_TOP - C * 0.02, z0 + inset),
        Vec3::new(front - inset, COALS_TOP + C * 0.005, z1 - inset),
        Grain::Across,
    );
    add(bed.made_of(coals).varied(0.15, false), 71);
    let wall_side = if edge > 0.0 { back } else { front - C * 0.06 };
    let flue = Part::block(
        Vec3::new(wall_side, COALS_TOP, z0 + C * 0.14),
        Vec3::new(wall_side + C * 0.06, COALS_TOP + C * 0.3, z1 - C * 0.14),
        Grain::Up,
    );
    add(flue.made_of(brick).varied(0.55, false), 72);
    // The bench pin jutting past the top's front edge to the cell's: two
    // prongs either side of its V notch, joined behind it.
    let (p0, p1) = PIN;
    let toward = if edge > 0.0 { -1.0 } else { 1.0 };
    let notch = edge + toward * (INSET + PIN_OUT);
    let root_end = notch + toward * C * 0.08;
    let pin = |from: f32, to: f32, x0: f32, x1: f32| {
        Part::block(
            Vec3::new(x0.min(x1), TABLE_TOP, from),
            Vec3::new(x0.max(x1), TABLE_TOP + C * 0.025, to),
            Grain::Across,
        )
    };
    add(pin(p0, p0 + C * 0.06, edge, notch), 73);
    add(pin(p1 - C * 0.06, p1, edge, notch), 74);
    add(pin(p0, p1, notch, root_end), 75);
    // The skin slung under the top to catch filings.
    let skin = Part::block(
        Vec3::new(near + C * 0.05, TABLE_TOP - C * 0.16, C * 1.15),
        Vec3::new(far - C * 0.02, TABLE_TOP - C * 0.15, C * 1.85),
        Grain::Across,
    );
    add(skin.made_of(leather).varied(1.1, false), 76);
    parts
}

/// Where a tool of `kind` stands on the bench `piece` in the world (on flat
/// floor), and its room along the bench, or `None` for a kind it never
/// holds: the Crucible beside the furnace and the Draw Plate behind the
/// second cell, at the back; the rest along the front up to the bench pin.
pub(super) fn tool_spot(piece: &Piece, origin: DrawOrigin, kind: ItemKind) -> Option<(Vec3, f32)> {
    if !JEWELLERS_BENCH_TOOLS.contains(&kind) {
        return None;
    }
    let table = Table::of(piece);
    let ((back, front), (near, far), _) = bands(piece, table.length);
    let (at, room) = match kind {
        ItemKind::SmithsCrucible => (
            Vec3::new((back + front) / 2.0, TABLE_TOP, C * 0.82),
            C * 0.3,
        ),
        ItemKind::DrawPlate => (Vec3::new((back + front) / 2.0, TABLE_TOP, C * 1.4), C * 0.4),
        _ => {
            let small = &JEWELLERS_BENCH_TOOLS[2..];
            let place = small.iter().position(|&tool| tool == kind)?;
            let room = (SMALL_TO - INSET) / small.len() as f32;
            let along = INSET + room * (place as f32 + 0.5);
            (Vec3::new((near + far) / 2.0, TABLE_TOP, along), room)
        }
    };
    Some((Frame::of(piece, origin).place(at), room))
}

/// Where a lit bench's flames stand in its frame: on the furnace's coals.
pub(super) fn fire_place(piece: &Piece) -> Vec3 {
    let table = Table::of(piece);
    let ((back, front), ..) = bands(piece, table.length);
    Vec3::new(
        (back + front) / 2.0,
        COALS_TOP,
        (FURNACE.0 + FURNACE.1) / 2.0,
    )
}

/// The same in the world (on flat floor).
pub(super) fn fire_spot(piece: &Piece, origin: DrawOrigin) -> Vec3 {
    Frame::of(piece, origin).place(fire_place(piece))
}

#[cfg(test)]
mod tests;
