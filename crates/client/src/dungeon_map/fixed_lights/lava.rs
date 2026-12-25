//! Lava's glow: pools glow orange all over, drawn as areas (`radiance`).

use bevy::prelude::*;
use shared::dungeon::{Cell, Level};

/// Lava's glow as linear RGB: a deep orange.
const LAVA_GLOW: Vec3 = Vec3::new(1.0, 0.45, 0.1);

/// Every lava cell with its glow.
pub(super) fn lava_cells(level: &Level) -> Vec<((i64, i64), Vec3)> {
    let (min_x, min_y, width, height) = level.bounds();
    (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&(x, y)| level.cell(x, y) == Cell::Lava)
        .map(|cell| (cell, LAVA_GLOW))
        .collect()
}
