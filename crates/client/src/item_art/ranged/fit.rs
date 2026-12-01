//! Placing a model in millimetres to fill its cells, with room for its black edge.
//! A long thing (a bow, an arrow) is squeezed along its length but much less across,
//! as weapons are, or a longbow would be a black line; a round or square thing (a
//! chakram, a coil) keeps its proportions.

use bevy::prelude::*;

use super::super::{OUTLINE_PIXELS, VIEW_WIDTH};
use super::model::{Model, STUFFS, Stuff, Triangle};

/// How many of a picture's pixels are one cell, when drawn for a grid.
const PIXELS_PER_CELL: f32 = 64.0;
/// Pixels kept clear round a model, for its black edge.
const MARGIN_PIXELS: f32 = OUTLINE_PIXELS + 2.0;
/// How many millimetres across one cell shows at most, whatever its length shows.
const CELL_ACROSS_MM: f32 = 150.0;
/// How far it is turned along its length, so that its faces catch the light.
const TURN: f32 = 0.35;

/// How a model is fitted to its cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art) enum Fit {
    /// Squeezed along its length, less across.
    Long,
    /// Kept in proportion.
    Even,
}

/// The model's bounds once turned: lowest and highest corners.
fn bounds(model: &Model, turn: Quat) -> (Vec3, Vec3) {
    let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for triangle in model.triangles.iter().flatten() {
        for &corner in triangle {
            let corner = turn * corner;
            low = low.min(corner);
            high = high.max(corner);
        }
    }
    (low, high)
}

/// The model placed to fill these cells: its triangles by what they are made of.
pub(in crate::item_art) fn fitted(
    model: &Model,
    cells: (u8, u8),
    fit: Fit,
) -> Vec<(Stuff, Vec<Triangle>)> {
    let turn = Quat::from_rotation_y(TURN);
    let (low, high) = bounds(model, turn);
    let (wide, long) = (f32::from(cells.0), f32::from(cells.1));
    let world_per_pixel = VIEW_WIDTH / (wide.max(long) * PIXELS_PER_CELL);
    let room = |cells: f32| (cells * PIXELS_PER_CELL - 2.0 * MARGIN_PIXELS) * world_per_pixel;
    let size = (high - low).max(Vec3::splat(1.0));
    let along = room(long) / size.y;
    let across = room(wide) / size.x;
    let scale = match fit {
        Fit::Long => {
            let cell = PIXELS_PER_CELL * world_per_pixel;
            let across = across.min(cell / CELL_ACROSS_MM);
            Vec3::new(across, along, across)
        }
        Fit::Even => Vec3::splat(along.min(across)),
    };
    let middle = (low + high) / 2.0;
    let place = |corner: Vec3| (turn * corner - middle) * scale;
    STUFFS
        .iter()
        .zip(&model.triangles)
        .filter(|(_, triangles)| !triangles.is_empty())
        .map(|(&stuff, triangles)| {
            let placed = triangles.iter().map(|triangle| triangle.map(place));
            (stuff, placed.collect())
        })
        .collect()
}

/// Whether every corner of what was fitted is inside the picture with room for
/// its edge, for tests.
#[cfg(test)]
pub(in crate::item_art) fn inside(fitted: &[(Stuff, Vec<Triangle>)], cells: (u8, u8)) -> bool {
    let (wide, long) = (f32::from(cells.0), f32::from(cells.1));
    let world_per_pixel = VIEW_WIDTH / (wide.max(long) * PIXELS_PER_CELL);
    let half = |cells: f32| (cells * PIXELS_PER_CELL / 2.0 - OUTLINE_PIXELS) * world_per_pixel;
    let (x, y) = (half(wide) + 1e-3, half(long) + 1e-3);
    fitted
        .iter()
        .flat_map(|(_, triangles)| triangles.iter().flatten())
        .all(|corner| corner.x.abs() <= x && corner.y.abs() <= y)
}
