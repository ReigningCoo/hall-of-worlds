//! Furniture (`shared::furniture`) as models: each piece is a set of boards,
//! legs and blocks (`Part`s) in its own frame, which every cell it covers
//! draws its share of, so sight, memory and the edge of sight work cell by
//! cell as for floors. Wood grain and stone come from one grey atlas of Poly
//! Haven textures with its normal map (`textures/furniture_atlas.jpg`, made
//! by `cargo xtask textures`), tinted per vertex by the wood or stone and lit
//! where they stand; wooden tables' tops are worn. Tops stay
//! level on sloping ground, their legs reaching down to it. Black outlines.
//! Seats facing a table reach a little under its edge. Crafting benches are
//! a table with a shelf over its back (`crafting_bench.rs`); hearths a stone
//! stove with a hood, and a counter (`hearth.rs`); the Forge a raised hearth
//! with bellows, its working floor beside it (`forge.rs`). Cask racks are rails,
//! saddles or a stand under their casks (`cask_rack.rs`). Wine racks are a
//! diamond lattice against a wall, spirit racks three steps standing on the
//! table under them (`bottle_rack.rs`). Bar counters are a top over a front
//! panel, joining into runs, with shelves for vessels (`bar_counter.rs`);
//! what stands on one stands that much higher than on a table. Fireplaces
//! are stone, a chimney breast over the fire, with fire tools and a log
//! basket (`fireplace.rs`). Settles are benches boxed in, with a tall back
//! (`settle.rs`).

// Split into files (`cargo xtask lint` keeps files small).
mod atlas;
mod bar_counter;
mod benches;
mod bottle_rack;
mod cask_rack;
mod chairs;
mod colour;
mod crafting_bench;
mod draw;
mod fireplace;
mod floor_boxes;
mod forge;
mod frame;
mod games_table;
mod glass_furnace;
mod hearth;
mod jewellers_bench;
mod kiln;
mod lapidary_wheel;
mod leather_bench;
mod loom;
mod part;
mod potters_wheel;
mod seats;
mod settle;
mod spinning_wheel;
mod stone_tables;
mod tables;
mod tailor_table;
mod tannery;
mod wooden_tables;
mod workbench;

use bevy::prelude::*;
use part::{Grain, Part};
use shared::dungeon::Level;

use super::CELL_SIZE;
use super::walls::{Layers, Scene};

pub(super) use bar_counter::{bar_height, bar_vessel_spot, lift_on};
pub(super) use bottle_rack::{TALLEST as TALLEST_BOTTLE, bottle_rack_height, bottle_spot};
pub(super) use cask_rack::{cask_scale, cask_spot, rack_height};
pub(super) use colour::of as material_colour;
pub(super) use crafting_bench::{ghost_boxes, tool_spot};
pub(super) use fireplace::basket_spot;
pub(super) use floor_boxes::floor_boxes;
pub(super) use hearth::firebox;

/// How high a table's top is, and how thick.
pub(super) const TABLE_TOP: f32 = CELL_SIZE * 0.39;
const TOP_THICKNESS: f32 = CELL_SIZE * 0.05;
/// How far a table's top stands in from the edges of its cells.
const INSET: f32 = CELL_SIZE * 0.07;

/// The part of any piece of furniture at `(x, y)`, and of any standing on
/// it: lit if in sight, else sepia.
pub(super) fn build_furniture(layers: &mut Layers, scene: &Scene, (x, y): (i64, i64)) {
    if let Some(piece) = scene.level.furniture_at(x, y) {
        build_piece(layers, scene, piece, (x, y));
    }
    if let Some(piece) = scene.level.furniture_on_top_at(x, y) {
        build_piece(layers, scene, piece, (x, y));
    }
}

/// The part of `piece` at `(x, y)`.
fn build_piece(
    layers: &mut Layers,
    scene: &Scene,
    piece: &shared::furniture::Piece,
    (x, y): (i64, i64),
) {
    let (parts, beyond) = parts_of(scene.level, piece);
    draw::draw_parts(layers, scene, (piece, &parts), (x, y), beyond);
}

/// What `piece` is made of, and how far past the low and high edges of its
/// cells it reaches (a seat's front under a table's edge). Nothing for what is
/// drawn with decor.
fn parts_of(level: &Level, piece: &shared::furniture::Piece) -> (Vec<Part>, (Vec3, Vec3)) {
    let mut beyond = (Vec3::ZERO, Vec3::ZERO);
    let parts = tables::parts(piece)
        .or_else(|| crafting_bench::parts(piece))
        .or_else(|| cask_rack::parts(piece))
        .or_else(|| bottle_rack::parts(piece))
        .or_else(|| bar_counter::parts(level, piece))
        .or_else(|| fireplace::parts(piece))
        .or_else(|| games_table::parts(piece))
        // Candles, barrels, sacks, beds, chests and wardrobes are drawn with
        // decor, in their own colours (`decor`), and the Astrolabe by itself
        // (`crate::astrolabe`).
        .or_else(|| {
            use shared::furniture::Furniture::{
                Astrolabe, Barrel, Bed, Candles, Chest, Sacks, Wardrobe,
            };
            let decor = matches!(
                piece.furniture,
                Candles { .. }
                    | Barrel { .. }
                    | Sacks { .. }
                    | Bed { .. }
                    | Chest { .. }
                    | Wardrobe { .. }
                    | Astrolabe
            );
            decor.then(Vec::new)
        });
    let parts = match parts {
        Some(parts) if piece.furniture.stands_on_furniture() => {
            // As much higher as what it stands on is than a table.
            let under = level.furniture_at(piece.at.0, piece.at.1);
            let lift = Vec3::Y * under.map_or(0.0, lift_on);
            (parts.into_iter())
                .map(|part| part::Part {
                    low: part.low + lift,
                    high: part.high + lift,
                    ..part
                })
                .collect()
        }
        Some(parts) => parts,
        None => {
            let under_table = seats::faces_table(level, piece);
            if under_table {
                let (dx, dy) = piece.facing.beside((0, 0));
                let ahead = Vec3::new(dx as f32, 0.0, dy as f32) * seats::OVERHANG;
                beyond = (ahead.min(Vec3::ZERO).abs(), ahead.max(Vec3::ZERO));
            }
            seats::parts(piece, under_table).unwrap_or_default()
        }
    };
    (parts, beyond)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod seats_tests;
