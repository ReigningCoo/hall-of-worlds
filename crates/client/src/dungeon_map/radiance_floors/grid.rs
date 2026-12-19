//! Radiance cascades' probes pinned to the world (owner, 2026-12-19): a fixed
//! spacing per cell, the probe count following the area to be lit (capped),
//! and the area's corner snapped to a multiple of the top cascade's spacing,
//! so every cascade's probes stay on the same world points as the view moves
//! or zooms, and the light doesn't shimmer. The area covers the sight mask's
//! (`MaskArea`) and is placed in the same set, right after it.
//!
//! When the mask is wider than the cap allows, the spacing doubles (as often
//! as needed): far out the probes are coarser, but still pinned.

use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::MaskArea;
use crate::common::DrawnGround;

/// What radiance asks of the grid (`radiance`'s tuning): probes a cell, the
/// most probes each way, and how many cascades (each halving the probes).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct GridAsk {
    pub per_cell: f32,
    pub most: u32,
    pub cascades: usize,
}

impl Default for GridAsk {
    fn default() -> Self {
        Self {
            per_cell: 4.0,
            most: 256,
            cascades: 5,
        }
    }
}

/// Where radiance's probes are: the area they cover (drawing-origin world
/// `x` and `z`, `min` to `max`) and cascade 0's probes each way over it,
/// always a multiple of the top cascade's halving. `None` until the mask has
/// an area. Cascade `i`'s probe `n` is at `min + (n + 0.5) · spacing · 2^i`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct ProbeGrid(pub Option<Grid>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub min: Vec2,
    pub max: Vec2,
    pub probes: UVec2,
}

impl Grid {
    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    /// Cascade 0's spacing in world units (the same both ways).
    pub fn spacing(&self) -> f32 {
        self.size().x / self.probes.x as f32
    }
}

/// Probe counts are rounded up to a multiple of this (or of the top
/// cascade's halving, if larger), so small changes of the mask's area don't
/// resize every picture.
const BUCKET: u32 = 32;

/// The grid covering `mask` (`min`, `max`), `origin` the drawing origin's
/// cell on the level's own count, so the snapping holds when it moves.
pub fn grid_for((min, max): (Vec2, Vec2), origin: (i64, i64), ask: GridAsk) -> Grid {
    let halving = 1u32 << ask.cascades.saturating_sub(1).min(16);
    let bucket = halving.max(BUCKET);
    let most = ask.most.max(bucket);
    let mut spacing = CELL_SIZE / ask.per_cell.max(0.125);
    loop {
        let top = spacing * halving as f32;
        // Only the origin's place modulo the top spacing matters: worked out
        // in f64, as far out the level's own count is too big for an f32.
        let modulo = |cell: i64| (cell as f64 * f64::from(CELL_SIZE)).rem_euclid(f64::from(top));
        let shift = Vec2::new(modulo(origin.0) as f32, modulo(origin.1) as f32);
        let low = ((min + shift) / top).floor() * top - shift;
        let high = ((max + shift) / top).ceil() * top - shift;
        let needed = ((high - low) / spacing).round().as_uvec2();
        let probes = needed.map(|n| n.div_ceil(bucket).max(1) * bucket);
        if probes.max_element() <= most || spacing > CELL_SIZE * 1024.0 {
            return Grid {
                min: low,
                max: low + probes.as_vec2() * spacing,
                probes,
            };
        }
        spacing *= 2.0;
    }
}

/// Places the grid over the mask whenever the mask or the ask changes (the
/// lit surfaces are told by `follow_radiance`, right after).
pub(super) fn place_grid(
    (area, ask, heights): (Res<MaskArea>, Res<GridAsk>, Res<DrawnGround>),
    mut grid: ResMut<ProbeGrid>,
) {
    if !area.is_changed() && !ask.is_changed() && !heights.is_changed() {
        return;
    }
    let origin = (heights.origin.x, heights.origin.y);
    grid.set_if_neq(ProbeGrid(area.0.map(|mask| grid_for(mask, origin, *ask))));
}

#[cfg(test)]
mod tests;
