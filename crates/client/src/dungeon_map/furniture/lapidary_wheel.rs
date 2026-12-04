//! The Lapidary Wheel (`Craft::LapidaryWheel`, jewellery plan PR 5):
//! wooden, 1 × 1. A sturdy low frame (four legs and rails under a top);
//! on the top the Lap, a flat round iron wheel turning on its spindle, with
//! a drip pot on a post over it; under the top the big wooden drive wheel
//! with its crank, belted up to the spindle; and a little box of abrasive
//! grit on the top's corner. Round things are drawn as crossed boxes.

use bevy::prelude::*;
use shared::furniture::{Material, Piece, Stone, Wood};

use super::super::CELL_SIZE;
use super::crafting_bench::shelf_band;
use super::tables::Table;
use super::{Grain, INSET, Part};

const C: f32 = CELL_SIZE;
/// How high the frame's top is, where the Lap turns.
pub(super) const TOP: f32 = C * 0.36;
const TOP_THICKNESS: f32 = C * 0.04;
/// How high the Lap stands over the top, and its half width.
pub(super) const LAP_TOP: f32 = TOP + C * 0.05;
const LAP: f32 = C * 0.24;

/// A round thing lying flat round `middle` (x and z), from `low` to `high`:
/// two crossed boxes, an octagon from above.
pub(super) fn round(middle: Vec3, half: f32, low: f32, high: f32) -> [Part; 2] {
    let narrow = half * 0.42;
    let piece = |x: f32, z: f32| {
        Part::block(
            Vec3::new(middle.x - x, low, middle.z - z),
            Vec3::new(middle.x + x, high, middle.z + z),
            Grain::Across,
        )
    };
    [piece(half, narrow), piece(narrow, half)]
}

/// The Lapidary Wheel's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let (deep, long) = (table.length, table.width);
    let oak = Material::Wood(Wood::Oak);
    let iron = Material::Stone(Stone::Slate);
    let (x0, x1, z0, z1) = (INSET, deep - INSET, INSET, long - INSET);
    let mut parts = Vec::new();
    let mut add = |part: Part, choice: i64| parts.push(table.vary(part, choice));
    let leg = C * 0.06;
    for (i, (x, z)) in [
        (x0, z0),
        (x1 - leg, z0),
        (x0, z1 - leg),
        (x1 - leg, z1 - leg),
    ]
    .into_iter()
    .enumerate()
    {
        let post = Part::block(
            Vec3::new(x, 0.0, z),
            Vec3::new(x + leg, TOP - TOP_THICKNESS, z + leg),
            Grain::Up,
        );
        add(post.made_of(oak), 80 + i as i64);
    }
    // Rails low down along both long sides, and the top.
    for (i, x) in [x0, x1 - leg].into_iter().enumerate() {
        let rail = Part::block(
            Vec3::new(x, C * 0.06, z0),
            Vec3::new(x + leg, C * 0.1, z1),
            Grain::Across,
        );
        add(rail.made_of(oak), 84 + i as i64);
    }
    let top = Part::block(
        Vec3::new(x0, TOP - TOP_THICKNESS, z0),
        Vec3::new(x1, TOP, z1),
        Grain::Across,
    );
    add(top.made_of(oak), 86);
    // The Lap in the middle of the top, its spindle's cap on it.
    let middle = Vec3::new(deep / 2.0, 0.0, long / 2.0);
    for (i, part) in round(middle, LAP, TOP, LAP_TOP).into_iter().enumerate() {
        add(part.made_of(iron).varied(0.75, false), 87 + i as i64);
    }
    for (i, part) in round(middle, C * 0.04, LAP_TOP, LAP_TOP + C * 0.03)
        .into_iter()
        .enumerate()
    {
        add(part.made_of(iron).varied(0.5, false), 89 + i as i64);
    }
    // The drip pot on its post at the back, over the Lap's edge.
    let (back, front) = shelf_band(piece, deep);
    let rear = if back < deep / 2.0 {
        back + C * 0.04
    } else {
        front - C * 0.1
    };
    let post = Part::block(
        Vec3::new(rear, TOP, z0 + C * 0.04),
        Vec3::new(rear + C * 0.05, TOP + C * 0.32, z0 + C * 0.09),
        Grain::Up,
    );
    add(post.made_of(oak), 91);
    let arm = Part::block(
        Vec3::new(rear, TOP + C * 0.28, z0 + C * 0.04),
        Vec3::new(rear + C * 0.05, TOP + C * 0.31, middle.z),
        Grain::Across,
    );
    add(arm.made_of(oak), 92);
    let pot_at = Vec3::new(rear + C * 0.025, 0.0, middle.z - C * 0.06);
    for (i, part) in round(pot_at, C * 0.06, TOP + C * 0.18, TOP + C * 0.28)
        .into_iter()
        .enumerate()
    {
        let clay = Material::Wood(Wood::Cherry);
        add(part.made_of(clay).varied(1.2, false), 93 + i as i64);
    }
    // The drive wheel under the top, upright along the bench, its crank.
    let (w0, w1) = (middle.x - C * 0.025, middle.x + C * 0.025);
    let hub = Vec3::new(0.0, C * 0.2, middle.z);
    let radius = C * 0.15;
    for (i, (up, along)) in [(radius, radius * 0.42), (radius * 0.42, radius)]
        .into_iter()
        .enumerate()
    {
        let wheel = Part::block(
            Vec3::new(w0, hub.y - up, hub.z - along),
            Vec3::new(w1, hub.y + up, hub.z + along),
            Grain::Up,
        );
        add(wheel.made_of(oak).varied(0.85, false), 95 + i as i64);
    }
    // The crank: an arm out from the hub and a handle at its end.
    let crank = Part::block(
        Vec3::new(w1, hub.y - C * 0.015, hub.z),
        Vec3::new(w1 + C * 0.02, hub.y + C * 0.015, hub.z + C * 0.12),
        Grain::Across,
    );
    add(crank.made_of(iron).varied(0.5, false), 97);
    let handle = Part::block(
        Vec3::new(w1 + C * 0.02, hub.y - C * 0.015, hub.z + C * 0.1),
        Vec3::new(w1 + C * 0.1, hub.y + C * 0.015, hub.z + C * 0.13),
        Grain::Across,
    );
    add(handle.made_of(oak), 98);
    // A little box of grit on the top's front corner.
    let corner = if back < deep / 2.0 {
        x1 - C * 0.16
    } else {
        x0 + C * 0.02
    };
    let grit = Part::block(
        Vec3::new(corner, TOP, z1 - C * 0.16),
        Vec3::new(corner + C * 0.14, TOP + C * 0.05, z1 - C * 0.02),
        Grain::Across,
    );
    add(grit.made_of(oak).varied(0.9, false), 99);
    parts
}

#[cfg(test)]
mod tests;
