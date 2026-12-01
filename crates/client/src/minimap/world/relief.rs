//! The lie of the land under a chunk's kept colours: how steeply it slopes at
//! each stored point, for hill shading when the map is painted (`shade.rs`).

use shared::poi::CHUNK_SIZE;

use crate::common::CurrentWorld;

// How the ground slopes at a stored point: height gained per world point
// going east, and going south. Flat ground, the sea and ice are `[0.0, 0.0]`.
pub(super) use crate::minimap::shade::Slope;

/// The heights at a chunk's stored points, with a one-point strip all round
/// it, so the points on its edges have neighbours too.
pub(super) struct Relief {
    /// Points across a row of the chunk itself.
    across: usize,
    rows: usize,
    /// Heights in rows of `across + 2`, the strip included.
    heights: Vec<f64>,
    /// Heights under this are water, counted at it so water stays flat.
    water: f64,
}

impl Relief {
    /// Room for a chunk of `across` by `rows` stored points.
    pub(super) fn new(across: usize, rows: usize, water: f64) -> Self {
        Self {
            across,
            rows,
            heights: vec![water; (across + 2) * (rows + 2)],
            water,
        }
    }

    /// Keeps the height at a stored point of the chunk (columns and rows from
    /// 0), or at the strip round it (from -1 to `across` and `rows`).
    pub(super) fn set(&mut self, column: i64, row: i64, height: f64) {
        let at = (row + 1) as usize * (self.across + 2) + (column + 1) as usize;
        self.heights[at] = height.max(self.water);
    }

    /// Samples the strip round the chunk from the surface (heights only, no
    /// climate), at the same spacing as its stored points.
    pub(super) fn fill_strip(
        &mut self,
        world: &CurrentWorld,
        (chunk_x, chunk_y): (i64, i64),
        step: i64,
    ) {
        let width = world.surface.width();
        let (across, rows) = (self.across as i64, self.rows as i64);
        let sample = |relief: &mut Self, column: i64, row: i64| {
            let x = (chunk_x * CHUNK_SIZE + column * step + step / 2).rem_euclid(width);
            let y = chunk_y * CHUNK_SIZE + row * step + step / 2;
            relief.set(column, row, world.surface.sample(x, y).height);
        };
        for column in -1..=across {
            sample(self, column, -1);
            sample(self, column, rows);
        }
        for row in 0..rows {
            sample(self, -1, row);
            sample(self, across, row);
        }
    }

    /// Each stored point's slope, in the same order as the chunk's colours,
    /// from the heights either side of it `step` world points away.
    pub(super) fn slopes(&self, step: i64) -> Vec<Slope> {
        let wide = self.across + 2;
        let apart = (2 * step) as f64;
        let mut slopes = Vec::with_capacity(self.across * self.rows);
        for row in 1..=self.rows {
            for column in 1..=self.across {
                let at = |c: usize, r: usize| self.heights[r * wide + c];
                let east = (at(column + 1, row) - at(column - 1, row)) / apart;
                let south = (at(column, row + 1) - at(column, row - 1)) / apart;
                slopes.push([east as f32, south as f32]);
            }
        }
        slopes
    }
}

#[cfg(test)]
mod tests;
