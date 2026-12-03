//! Tables and table-like pieces as pictures: a board top on legs, a games
//! table's board, a crafting bench's shelf, a bar counter's front.

use bevy::prelude::*;
use shared::bar::{BarCounter, BarKind};
use shared::furniture::TableStyle;

use super::CELL;
use crate::item_art::ranged::model::{Model, Stuff};

/// How high a table's top is, and how thick.
const TOP: f32 = 0.39 * CELL;
const THICK: f32 = 40.0;
/// A leg's half width.
const LEG: f32 = 35.0;

/// A top `length` by `depth` at `height`, its middle over the origin.
pub(super) fn top(model: &mut Model, length: f32, depth: f32, height: f32) {
    let half = Vec3::new(length / 2.0 - 40.0, THICK / 2.0, depth / 2.0 - 40.0);
    model.block(Stuff::Main, Vec3::new(0.0, height - THICK / 2.0, 0.0), half);
}

/// A square leg from the floor to `height` at `(x, z)`.
pub(super) fn leg(model: &mut Model, (x, z): (f32, f32), height: f32) {
    let half = Vec3::new(LEG, height / 2.0, LEG);
    model.block(Stuff::Main, Vec3::new(x, height / 2.0, z), half);
}

/// Four legs in from the corners of `length` by `depth`.
pub(super) fn four_legs(model: &mut Model, length: f32, depth: f32, height: f32) {
    let (x, z) = (length / 2.0 - 110.0, depth / 2.0 - 110.0);
    for corner in [(-x, -z), (x, -z), (-x, z), (x, z)] {
        leg(model, corner, height);
    }
}

/// A table by its style.
pub(super) fn table(model: &mut Model, style: TableStyle, length: f32, depth: f32) {
    top(model, length, depth, TOP);
    let under = TOP - THICK;
    match style {
        TableStyle::Pedestal => {
            let column = Vec3::new(90.0, under / 2.0, 90.0);
            model.block(Stuff::Main, Vec3::new(0.0, under / 2.0, 0.0), column);
            let feet = [
                Vec3::new(length / 3.0, 30.0, 60.0),
                Vec3::new(60.0, 30.0, depth / 3.0),
            ];
            for foot in feet {
                model.block(Stuff::Main, Vec3::new(0.0, 30.0, 0.0), foot);
            }
        }
        TableStyle::Trestle | TableStyle::PlankLegs => {
            // A board or A-frame at each end, a stretcher between.
            let x = length / 2.0 - 150.0;
            for end in [-x, x] {
                let half = Vec3::new(30.0, under / 2.0, depth / 2.0 - 120.0);
                model.block(Stuff::Main, Vec3::new(end, under / 2.0, 0.0), half);
            }
            let stretcher = Vec3::new(x, 30.0, 30.0);
            model.block(Stuff::Main, Vec3::new(0.0, under * 0.4, 0.0), stretcher);
        }
        _ => four_legs(model, length, depth, under),
    }
}

/// A games table: a small joined table, its board dark and light.
pub(super) fn games_table(model: &mut Model, length: f32, depth: f32) {
    table(model, TableStyle::Joined, length, depth);
    let square = (length - 300.0) / 4.0;
    for row in 0..4 {
        for file in 0..4 {
            let stuff = match (row + file) % 2 {
                0 => Stuff::Dark,
                _ => Stuff::Light,
            };
            let x = (file as f32 - 1.5) * square;
            let z = (row as f32 - 1.5) * square;
            let half = Vec3::new(square / 2.0, 6.0, square / 2.0);
            model.block(stuff, Vec3::new(x, TOP + 6.0, z), half);
        }
    }
}

/// A crafting bench: a joined table with a shelf over its back.
pub(super) fn crafting_bench(model: &mut Model, length: f32, depth: f32) {
    table(model, TableStyle::Joined, length, depth);
    let back = -depth / 2.0 + 140.0;
    let shelf = TOP + 260.0;
    for x in [-length / 2.0 + 120.0, length / 2.0 - 120.0] {
        let half = Vec3::new(30.0, 130.0, 30.0);
        model.block(Stuff::Main, Vec3::new(x, TOP + 130.0, back), half);
    }
    let board = Vec3::new(length / 2.0 - 60.0, 20.0, 90.0);
    model.block(Stuff::Main, Vec3::new(0.0, shelf, back), board);
    // A vice at the front of one end.
    let vice = Vec3::new(60.0, 50.0, 40.0);
    model.block(
        Stuff::Metal,
        Vec3::new(length / 2.0 - 160.0, TOP, depth / 2.0 - 40.0),
        vice,
    );
}

/// A bar counter: a top over a front panel, a shelf behind; a flap's board
/// lifted upright.
pub(super) fn bar_counter(model: &mut Model, counter: BarCounter, length: f32) {
    let height = 0.55 * CELL;
    let depth = CELL;
    if counter.kind == BarKind::Flap {
        let board = Vec3::new(length / 2.0 - 60.0, height / 2.0, 20.0);
        model.block(
            Stuff::Main,
            Vec3::new(0.0, height / 2.0, -depth / 4.0),
            board,
        );
        return;
    }
    top(model, length, depth * 0.6, height);
    let panel = Vec3::new(length / 2.0 - 40.0, height / 2.0 - THICK, 20.0);
    model.block(
        Stuff::Main,
        Vec3::new(0.0, height / 2.0, depth * 0.25),
        panel,
    );
    let shelf = match counter.kind {
        BarKind::Double => height + 250.0,
        _ => height * 0.35,
    };
    let board = Vec3::new(length / 2.0 - 60.0, 15.0, 100.0);
    model.block(Stuff::Main, Vec3::new(0.0, shelf, -depth * 0.15), board);
    if counter.kind == BarKind::Double {
        for x in [-length / 2.0 + 80.0, length / 2.0 - 80.0] {
            leg(model, (x, -depth * 0.15), shelf);
        }
    }
}
