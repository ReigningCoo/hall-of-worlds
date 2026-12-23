//! The drawn ground under the target's feet, for the target ring (`target`)
//! to be drawn on: the very triangles the ground is made of, so the ring lies
//! on every bump of it (owner, 2026-12-23), in the browser too, where Bevy's
//! own projected decals can't be drawn.

use bevy::prelude::*;

use super::{TokenView, ViewGrid};
use crate::common::{DrawnGround, HallBend, Other, SmoothPosition, Target};

/// A corner of the ground, `from` the target's feet along the ground (3D
/// units); every three make a triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingCorner {
    pub at: Vec3,
    pub from: Vec2,
}

/// The ground under the target, whole triangles at least as far out as its
/// ring; empty with no target. The current view fills it each frame.
#[derive(Resource, Default, Debug)]
pub struct RingGround {
    /// The target's token, and where its feet are.
    pub view: Option<Entity>,
    pub feet: Vec3,
    pub corners: Vec<RingCorner>,
}

/// Every frame on a level or in the Hall, once tokens are placed.
pub(super) fn find_ring_ground(
    (target, grid): (Res<Target>, Res<ViewGrid>),
    (heights, bend): (Res<DrawnGround>, Res<HallBend>),
    owners: Query<(&Other, &SmoothPosition)>,
    views: Query<(Entity, &TokenView, &Transform)>,
    mut ring: ResMut<RingGround>,
) {
    ring.view = None;
    ring.corners.clear();
    let found = views.iter().find_map(|(entity, view, transform)| {
        let (other, position) = owners.get(view.owner).ok()?;
        (target.0 == Some(other.id)).then_some((entity, view, transform, position))
    });
    let Some((entity, view, transform, position)) = found else {
        return;
    };
    ring.view = Some(entity);
    ring.feet = transform.translation;
    let middle = heights.origin.cells(position.x, position.y);
    let reach = view.ring_radius() / grid.cell_size;
    for square in squares(middle, reach) {
        let (x, y) = heights.origin.cell_of(square);
        if !heights.covers(x, y) {
            continue;
        }
        ring.corners
            .extend(cell_corners(square).map(|at| RingCorner {
                at: grid.at(&heights, &bend, at.x, at.y),
                from: (at - middle) * grid.cell_size,
            }));
    }
}

/// The middles of the cells within `reach` of `middle`, in cells.
fn squares(middle: Vec2, reach: f32) -> impl Iterator<Item = Vec2> {
    let first = (middle - reach).round().as_ivec2();
    let last = (middle + reach).round().as_ivec2();
    (first.y..=last.y)
        .flat_map(move |y| (first.x..=last.x).map(move |x| Vec2::new(x as f32, y as f32)))
}

/// A cell's four triangles, meeting at its middle as the ground's do
/// (`DrawnGround`), facing up.
fn cell_corners(middle: Vec2) -> [Vec2; 12] {
    let [nw, ne, se, sw] =
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, y)| middle + vec2(x, y));
    [
        middle, ne, nw, middle, se, ne, middle, sw, se, middle, nw, sw,
    ]
}

#[cfg(test)]
mod tests;
