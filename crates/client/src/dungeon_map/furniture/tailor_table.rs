//! The Tailor's Table (`Craft::TailorTable`, tailoring plan PR 4): a joined
//! table, wooden, 1 × 2, with a bolt of cloth lying along its back (the side
//! by the wall), a pile of folded cloth and a measuring stick beside it; the
//! Shears, Needle and Vat on the top in front, each in its own third.

use bevy::prelude::*;
use shared::crafting_bench::TAILOR_TABLE_TOOLS;
use shared::furniture::{Material, Piece, Wood};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::crafting_bench::shelf_band;
use super::frame::Frame;
use super::tables::Table;
use super::{Grain, INSET, Part, TABLE_TOP, wooden_tables};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// How high the bolt of cloth lies over the top.
pub(super) const BOLT_TOP: f32 = TABLE_TOP + C * 0.1;

/// The Tailor's Table's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let mut parts = wooden_tables::joined(&table);
    let (back, front) = shelf_band(piece, table.length);
    let middle = (back + front) / 2.0;
    let mut add = |part: Part, choice: i64| parts.push(table.vary(part, choice));
    // A bolt of cloth lying along the back, most of its length.
    let near = INSET + C * 0.06;
    let bolt = Part::block(
        Vec3::new(middle - C * 0.05, TABLE_TOP, near),
        Vec3::new(middle + C * 0.05, BOLT_TOP, near + C * 1.1),
        Grain::Across,
    );
    add(
        bolt.made_of(Material::Wood(Wood::Ash)).varied(1.35, false),
        190,
    );
    // Folded cloth piled at the far end.
    let far = table.width - INSET - C * 0.06;
    for (i, (wood, shade)) in [(Wood::Ebony, 1.2), (Wood::Ash, 1.3), (Wood::Walnut, 0.9)]
        .into_iter()
        .enumerate()
    {
        let y = TABLE_TOP + C * 0.025 * i as f32;
        let fold = Part::block(
            Vec3::new(back, y, far - C * 0.3),
            Vec3::new(front, y + C * 0.025, far),
            Grain::Across,
        );
        add(
            fold.made_of(Material::Wood(wood)).varied(shade, false),
            191 + i as i64,
        );
    }
    // A measuring stick along the back edge, between them.
    let stick = Part::block(
        Vec3::new(back, TABLE_TOP, near + C * 1.15),
        Vec3::new(back + C * 0.03, TABLE_TOP + C * 0.012, far - C * 0.32),
        Grain::Across,
    );
    add(stick.made_of(Material::Wood(Wood::Beech)), 194);
    parts
}

/// Where a tool of `kind` lies on the Tailor's Table `piece` in the world
/// (on the level's flat floor), and its room along it, or `None` for a kind
/// it never holds: each in its own third along the front of the top.
pub(super) fn tool_spot(piece: &Piece, origin: DrawOrigin, kind: ItemKind) -> Option<(Vec3, f32)> {
    let place = TAILOR_TABLE_TOOLS.iter().position(|&tool| tool == kind)?;
    let table = Table::of(piece);
    let (back, front) = shelf_band(piece, table.length);
    let (from, to) = match back < table.length / 2.0 {
        true => (front, table.length - INSET),
        false => (INSET, back),
    };
    let count = TAILOR_TABLE_TOOLS.len() as f32;
    let along = table.width * (1.0 + 2.0 * place as f32) / (2.0 * count);
    let room = table.width / count;
    let at = Vec3::new((from + to) / 2.0, TABLE_TOP, along);
    Some((Frame::of(piece, origin).place(at), room))
}

#[cfg(test)]
mod tests;
