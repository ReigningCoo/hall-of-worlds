//! How the banks of outside water are smoothed: drawn, not played, so a cell
//! is still wet or dry as it always was.
//!
//! Each point of a shore is moved towards where the water, blurred over the
//! cells round it, is as wet as along a straight shore. So a bank going in
//! steps of a cell slopes instead, and a straight one wanders a little. A
//! point's move depends only on the blurred cells round it, so the quarters
//! and cells it is drawn in agree on it and never part.

use bevy::prelude::*;
use shared::dungeon::Level;

use super::{CELL_SIZE, LooksLiquid, Point, Rings, is_narrow};

/// The furthest a shore moves, either way, in cells: less than a shore stands
/// back from its cell's edge and middle (a quarter of a cell).
const MOST: f32 = 0.22;

/// How wet the blur is along a straight shore, a quarter of a cell inside the
/// first wet cell.
const SHORE: f32 = 0.625;

/// How far a straight shore wanders, as wetness.
const WANDER: f32 = 0.05;

/// Pieces a straight shore is cut into, in a quarter, so that it can bend.
const PIECES: usize = 3;

/// The blurred water round one cell, by the nine cells' middles.
pub struct Bank {
    /// How wet, 0 to 1.
    wet: [[f32; 3]; 3],
    /// Whether the shores there may move, 0 or 1 (between them, partly).
    free: [[f32; 3]; 3],
    cell: (i64, i64),
}

impl Bank {
    /// The banks of the liquid cell `(x, y)`: `None` where nothing may move.
    pub(super) fn of(level: &Level, (x, y): (i64, i64)) -> Option<Self> {
        let at = |row: usize, column: usize| (x + column as i64 - 1, y + row as i64 - 1);
        let each = |value: &dyn Fn((i64, i64)) -> f32| {
            std::array::from_fn(|row| std::array::from_fn(|column| value(at(row, column))))
        };
        let free: [[f32; 3]; 3] = each(&|cell| f32::from(u8::from(moves(level, cell))));
        if free.iter().flatten().all(|&free| free == 0.0) {
            return None;
        }
        Some(Self {
            wet: each(&|cell| blurred(level, cell)),
            free,
            cell: (x, y),
        })
    }

    /// `rings` of the quarter `(sx, sz)` with the shore moved, cut into more
    /// pieces if it was straight.
    pub(super) fn smooth(&self, (sx, sz): (f32, f32), rings: Rings) -> Rings {
        let mut rings = if rings.shore.len() == 2 {
            Rings {
                shore: cut(&rings.shore),
                liquid: cut(&rings.liquid),
                floor: cut(&rings.floor),
            }
        } else {
            rings
        };
        for point in &mut rings.shore {
            let from_middle = Vec2::new(sx * point.0, sz * point.1) / CELL_SIZE;
            let moved = (from_middle + self.shift(from_middle)) * CELL_SIZE;
            *point = (sx * moved.x, sz * moved.y);
        }
        rings
    }

    /// How far a point of the shore moves, both in cells, the point from the
    /// middle of the cell.
    pub(super) fn shift(&self, at: Vec2) -> Vec2 {
        let (wet, slope) = blend(&self.wet, at);
        let steep = slope.length();
        let free = blend(&self.free, at).0;
        if steep < 0.01 || free <= 0.0 {
            return Vec2::ZERO;
        }
        let over = wet - SHORE + self.wander(at);
        // Too wet for a shore: out towards the dry side, down the slope.
        -slope / steep * (over / steep).clamp(-MOST, MOST) * free
    }

    /// Slow waves over the level, a few cells long.
    fn wander(&self, at: Vec2) -> f32 {
        let x = self.cell.0 as f64 + f64::from(at.x);
        let y = self.cell.1 as f64 + f64::from(at.y);
        let waves = (x * 1.9 + y * 0.7).sin() + (y * 2.3 - x * 0.9).sin();
        waves as f32 / 2.0 * WANDER
    }
}

/// A straight run of two points as `PIECES` pieces.
fn cut(ends: &[Point]) -> Vec<Point> {
    let (a, b) = (Vec2::from(ends[0]), Vec2::from(ends[1]));
    (0..=PIECES)
        .map(|i| a.lerp(b, i as f32 / PIECES as f32).into())
        .collect()
}

/// Whether the shores round a cell may move: only out in the open, away from
/// walls and ice (which liquid is drawn right up to), and not a narrow
/// channel's, which would close up.
fn moves(level: &Level, (x, y): (i64, i64)) -> bool {
    (-1..=1)
        .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
        .all(|(x, y)| {
            let cell = level.cell(x, y);
            let water = cell.looks_liquid();
            (cell.is_outside() || water) && !(water && is_narrow(level, x, y))
        })
}

/// How much of what is round a cell is liquid, the nearer counting for more.
fn blurred(level: &Level, (x, y): (i64, i64)) -> f32 {
    const WEIGHTS: [(i64, f32); 3] = [(-1, 0.25), (0, 0.5), (1, 0.25)];
    let mut wet = 0.0;
    for (dy, down) in WEIGHTS {
        for (dx, across) in WEIGHTS {
            if level.cell(x + dx, y + dy).looks_liquid() {
                wet += down * across;
            }
        }
    }
    wet
}

/// The value at a place between nine middles, and which way and how steeply
/// it rises there (each a cell).
fn blend(values: &[[f32; 3]; 3], at: Vec2) -> (f32, Vec2) {
    let place = (at + 1.0).clamp(Vec2::ZERO, Vec2::splat(2.0));
    let low = place.floor().min(Vec2::ONE);
    let t = place - low;
    let (row, column) = (low.y as usize, low.x as usize);
    let [a, b] = [values[row][column], values[row][column + 1]];
    let [c, d] = [values[row + 1][column], values[row + 1][column + 1]];
    let value = (a + (b - a) * t.x) * (1.0 - t.y) + (c + (d - c) * t.x) * t.y;
    let across = (b - a) * (1.0 - t.y) + (d - c) * t.y;
    let down = (c - a) * (1.0 - t.x) + (d - b) * t.x;
    (value, Vec2::new(across, down))
}

#[cfg(test)]
mod tests;
