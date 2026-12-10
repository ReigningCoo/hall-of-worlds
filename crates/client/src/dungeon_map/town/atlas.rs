//! What a town's roads, walls and roofs are drawn with, and where things are
//! in the town atlas (door pictures).

use shared::dungeon::Cell;
use shared::site::{BuildingKind, BuildingLook, RoofKind, WallKind};

use super::super::mesh::Built;
use super::{ATLAS_TILE_PIXELS, COLUMNS, FIRST_DOOR_TILE, GARDEN_TILE, Paint, ROWS};

/// Picture coordinates in a tile of the atlas, from coordinates in that tile.
pub(in crate::dungeon_map) fn atlas_uv(tile: usize, u: f32, v: f32) -> [f32; 2] {
    let (column, row) = (tile as f32 % COLUMNS, (tile as f32 / COLUMNS).floor());
    [
        (column + u.clamp(0.0, 1.0)) / COLUMNS,
        (row + v.clamp(0.0, 1.0)) / ROWS,
    ]
}

/// A road's texture, or a garden's tile.
pub(super) fn road_paint(cell: Cell) -> Option<Paint> {
    match cell {
        Cell::Garden => Some(Paint::Tile(GARDEN_TILE)),
        cell => Built::of_road(cell).map(Paint::Built),
    }
}

pub(super) fn wall_paint(kind: WallKind) -> Paint {
    Paint::Built(Built::of_walls(kind))
}

pub(super) fn roof_paint(kind: RoofKind) -> Paint {
    Paint::Built(Built::of_roof(kind))
}

/// Where a kind of building's door picture is in the atlas: left, top and
/// size, in pixels (the maps show it as a shop's sign).
pub fn door_picture(kind: BuildingKind) -> (u32, u32, u32) {
    let tile = (FIRST_DOOR_TILE + kind as usize) as u32;
    let (columns, size) = (COLUMNS as u32, ATLAS_TILE_PIXELS);
    ((tile % columns) * size, (tile / columns) * size, size)
}

pub(super) fn kind_index(building: &BuildingLook) -> usize {
    building.kind as usize
}
