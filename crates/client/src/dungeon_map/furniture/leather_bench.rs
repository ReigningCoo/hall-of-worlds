//! The Leatherworker's Bench (`Craft::LeatherBench`, leatherwork plan PR
//! 6): a joined bench with, along its back third (the side by the wall), a
//! stitching pony at one end (two tall boards clamped on a foot, a piece of
//! leather held between their jaws) and a rolled hide at the other; its four
//! tools lying on the top in front, each in its own quarter along it.

use bevy::prelude::*;
use shared::crafting_bench::LEATHER_BENCH_TOOLS;
use shared::furniture::{Material, Piece, Wood};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::crafting_bench::shelf_band;
use super::frame::Frame;
use super::tables::Table;
use super::{Grain, INSET, Part, TABLE_TOP, wooden_tables};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// How high the stitching pony's jaws stand over the top.
pub(super) const PONY_TOP: f32 = TABLE_TOP + C * 0.26;

/// The Leatherworker's Bench's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let mut parts = wooden_tables::joined(&table);
    let (back, front) = shelf_band(piece, table.length);
    let middle = (back + front) / 2.0;
    let near = INSET + C * 0.06;
    let mut add = |part: Part, choice: i64| parts.push(table.vary(part, choice));
    // The pony's foot, and its two jaws rising from it, a little apart.
    add(
        Part::block(
            Vec3::new(back, TABLE_TOP, near),
            Vec3::new(front, TABLE_TOP + C * 0.03, near + C * 0.16),
            Grain::Across,
        ),
        80,
    );
    for (i, z) in [near + C * 0.04, near + C * 0.09].into_iter().enumerate() {
        let jaw = Part::block(
            Vec3::new(middle - C * 0.05, TABLE_TOP + C * 0.03, z),
            Vec3::new(middle + C * 0.05, PONY_TOP, z + C * 0.03),
            Grain::Up,
        );
        add(jaw, 81 + i as i64);
    }
    // The leather held in its jaws, standing up out of them.
    let leather = Material::Wood(Wood::Cherry);
    let held = Part::block(
        Vec3::new(middle - C * 0.07, PONY_TOP - C * 0.08, near + C * 0.07),
        Vec3::new(middle + C * 0.07, PONY_TOP + C * 0.06, near + C * 0.09),
        Grain::Up,
    );
    add(held.made_of(leather).varied(1.15, false), 83);
    // A rolled hide lying along the far end of the band.
    let far = table.width - INSET - C * 0.04;
    let hide = Part::block(
        Vec3::new(middle - C * 0.07, TABLE_TOP, far - C * 0.42),
        Vec3::new(middle + C * 0.07, TABLE_TOP + C * 0.11, far),
        Grain::Across,
    );
    add(hide.made_of(leather).varied(1.25, false), 84);
    parts
}

/// Where a tool of `kind` lies on the bench `piece` in the world (on the
/// level's flat floor), and its room along the bench, or `None` for a kind
/// it never holds: each in its own quarter along the front of the top.
pub(super) fn tool_spot(piece: &Piece, origin: DrawOrigin, kind: ItemKind) -> Option<(Vec3, f32)> {
    let place = LEATHER_BENCH_TOOLS.iter().position(|&tool| tool == kind)?;
    let table = Table::of(piece);
    let (back, front) = shelf_band(piece, table.length);
    let (from, to) = match back < table.length / 2.0 {
        true => (front, table.length - INSET),
        false => (INSET, back),
    };
    let count = LEATHER_BENCH_TOOLS.len() as f32;
    let along = table.width * (1.0 + 2.0 * place as f32) / (2.0 * count);
    let room = table.width / count;
    let at = Vec3::new((from + to) / 2.0, TABLE_TOP, along);
    Some((Frame::of(piece, origin).place(at), room))
}

#[cfg(test)]
mod tests;
