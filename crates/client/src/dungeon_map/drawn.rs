//! Where a level's cells are drawn: in world units from the level's drawing
//! origin (`common::DrawOrigin`, kept in `DrawnGround::origin`), never from
//! the level's own count, which in the wilderness is too large for an `f32`.

use bevy::prelude::*;
use shared::spot::Spot;

use super::CELL_SIZE;
use crate::common::DrawOrigin;

/// A cell's middle as drawn at height 0, in world units.
pub(crate) fn cell_centre(origin: DrawOrigin, x: i64, y: i64) -> Vec3 {
    let at = origin.cell(x, y) * CELL_SIZE;
    Vec3::new(at.x, 0.0, at.y)
}

/// A place on the level given in units (`shared::spot`) as drawn at height
/// 0, in world units.
pub(crate) fn spot_point(origin: DrawOrigin, spot: Spot) -> Vec3 {
    let at = origin.units((spot.x, spot.y)) * CELL_SIZE;
    Vec3::new(at.x, 0.0, at.y)
}

/// Where a drawn place is, in cells from the origin (east, south): what
/// `DrawnGround::height_at` takes.
pub(crate) fn drawn_cells(point: Vec3) -> Vec2 {
    Vec2::new(point.x, point.z) / CELL_SIZE
}

/// A drawn place on the level, in units (`shared::spot`).
pub(crate) fn spot_of(origin: DrawOrigin, point: Vec3) -> Spot {
    let (x, y) = origin.units_of(drawn_cells(point));
    Spot::new(x, y)
}

/// The level's cell a drawn place is in.
pub(crate) fn cell_of(origin: DrawOrigin, point: Vec3) -> (i64, i64) {
    origin.cell_of(drawn_cells(point))
}

#[cfg(test)]
mod tests;
