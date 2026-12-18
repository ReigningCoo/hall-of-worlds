//! The walls and closed doors as one flat mesh for the scene: every bar of
//! `Level::wall_bars` and `Level::door_bar`, as the sight mask's `WallMap`
//! takes them, at least a scene pixel and a half thick so none slips between
//! pixels. Walls inside rock (walls all round) are left out.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::dungeon::{CELL_UNITS, Level};

use super::SCENE_PIXELS;
use crate::common::{CurrentDungeon, DrawOrigin, DrawnGround};
use crate::dungeon_map::CELL_SIZE;
use crate::dungeon_map::radiance_floors::MaskArea;

/// The walls' mesh and what it was built for: the level's changes, the
/// drawing origin and the least thickness.
#[derive(Resource)]
pub(super) struct WallShape {
    pub(super) mesh: Handle<Mesh>,
    pub(super) built_for: Option<(DrawOrigin, u32)>,
}

/// Builds the mesh again when the level, the drawing origin or the scene's
/// pixel size changes.
pub(super) fn rebuild_walls(
    dungeon: Res<CurrentDungeon>,
    heights: Res<DrawnGround>,
    area: Res<MaskArea>,
    mut shape: ResMut<WallShape>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some((min, max)) = area.0 else {
        return;
    };
    // A pixel and a half, in tenths of a world unit, so small changes of
    // the area don't rebuild it.
    let pixel = ((max - min) / SCENE_PIXELS as f32).max_element();
    let least = (pixel * 15.0).ceil() as u32;
    let wanted = Some((heights.origin, least));
    if shape.built_for == wanted && !dungeon.is_changed() {
        return;
    }
    shape.built_for = wanted;
    let mesh = wall_mesh(&dungeon.level, heights.origin, least as f32 / 10.0);
    if let Some(mut stored) = meshes.get_mut(&shape.mesh) {
        *stored = mesh;
    }
}

/// Every bar worth drawing, as rectangles in the scene's 2D places.
fn wall_mesh(level: &Level, origin: DrawOrigin, least: f32) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut indices = Vec::new();
    let bars_at = |x: i64, y: i64| {
        level
            .wall_bars(x, y)
            .or_else(|| level.door_bar(x, y).map(|bar| [bar, bar]))
    };
    let (min_x, min_y, width, height) = level.bounds();
    for y in min_y..min_y + height {
        for x in min_x..min_x + width {
            let Some(bars) = bars_at(x, y) else {
                continue;
            };
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            if near
                .iter()
                .all(|(dx, dy)| level.wall_bars(x + dx, y + dy).is_some())
            {
                continue;
            }
            for (low, high) in bars {
                let corner = |(ux, uy): (i64, i64)| {
                    let cells =
                        origin.cells(ux as f64 / CELL_UNITS as f64, uy as f64 / CELL_UNITS as f64);
                    cells * CELL_SIZE
                };
                let (a, b) = (corner(low), corner(high));
                let middle = (a + b) / 2.0;
                let half = ((b - a) / 2.0).max(Vec2::splat(least / 2.0));
                let (a, b) = (middle - half, middle + half);
                let first = positions.len() as u32;
                for (px, pz) in [(a.x, a.y), (b.x, a.y), (b.x, b.y), (a.x, b.y)] {
                    positions.push([px, -pz, 0.0]);
                }
                indices.extend([0, 2, 1, 0, 3, 2].map(|i| first + i));
            }
        }
    }
    let count = positions.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; count])
    .with_inserted_indices(Indices::U32(indices))
}
