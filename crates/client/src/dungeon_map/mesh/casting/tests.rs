use super::*;
use crate::dungeon_map::{CELL_SIZE, WALL_HEIGHT};
use bevy::mesh::VertexAttributeValues;

/// A yard of open ground with a length of wall across its middle.
fn yard_with_wall() -> Level {
    let mut level = Level::new(-6, -6, 13, 13);
    for y in -5..=5 {
        for x in -5..=5 {
            level.set(x, y, Cell::Ground);
        }
    }
    for x in -2..=2 {
        level.set(x, 0, Cell::Wall);
    }
    level
}

fn all_of(level: &Level) -> Sight {
    let mut sight = Sight::new(level);
    let (min_x, min_y, width, height) = level.bounds();
    for y in min_y..min_y + height {
        for x in min_x..min_x + width {
            sight.insert(x, y);
        }
    }
    sight
}

fn casting<'a>(level: &'a Level, remembered: &'a Sight) -> Casting<'a> {
    Casting {
        level,
        remembered,
        buildings: &[],
        fields: &[],
        walls: &[],
        above: Above::Nothing,
        open_air: false,
        heights: None,
    }
}

/// Every corner of what casts.
fn corners(casting: &Casting) -> Vec<Vec3> {
    let Some(mesh) = casting.build(&casting.cells()) else {
        return Vec::new();
    };
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => at.iter().map(|&at| at.into()).collect(),
        _ => panic!("no positions"),
    }
}

/// How high what casts is within half a cell of a cell's middle.
fn height_at(corners: &[Vec3], (x, y): (i64, i64)) -> f32 {
    let middle = Vec2::new(x as f32, y as f32) * CELL_SIZE;
    (corners.iter())
        .filter(|at| (at.xz() - middle).abs().max_element() <= CELL_SIZE / 2.0 + 0.01)
        .map(|at| at.y)
        .fold(0.0, f32::max)
}

#[test]
fn a_remembered_wall_casts_at_its_full_height() {
    let level = yard_with_wall();
    let seen = all_of(&level);
    let corners = corners(&casting(&level, &seen));
    assert_eq!(height_at(&corners, (0, 0)), WALL_HEIGHT);
    assert_eq!(
        height_at(&corners, (0, 3)),
        0.0,
        "open ground casts nothing"
    );
}

#[test]
fn nothing_unknown_casts() {
    let level = yard_with_wall();
    let none = Sight::new(&level);
    assert!(casting(&level, &none).cells().is_empty());
    assert!(corners(&casting(&level, &none)).is_empty());
    // One end of the wall seen: only that end casts.
    let mut some = Sight::new(&level);
    some.insert(-2, 0);
    let corners = corners(&casting(&level, &some));
    assert_eq!(height_at(&corners, (-2, 0)), WALL_HEIGHT);
    assert_eq!(height_at(&corners, (1, 0)), 0.0);
}

#[test]
fn walls_and_furniture_indoors_cast_nothing() {
    let mut level = yard_with_wall();
    for y in -5..=5 {
        for x in -5..=5 {
            if level.cell(x, y) == Cell::Ground {
                level.set(x, y, Cell::Floor);
            }
        }
    }
    let seen = all_of(&level);
    assert!(casting(&level, &seen).cells().is_empty());
}

#[test]
fn a_window_lets_light_through_between_its_sill_and_lintel() {
    let mut level = yard_with_wall();
    level.set(0, 0, Cell::Window);
    let seen = all_of(&level);
    let corners = corners(&casting(&level, &seen));
    let near = |at: &&Vec3| at.x.abs() < CELL_SIZE * 0.42 && at.z.abs() < CELL_SIZE / 2.0;
    let mut heights: Vec<f32> = corners.iter().filter(near).map(|at| at.y).collect();
    heights.sort_by(f32::total_cmp);
    heights.dedup();
    // The floor, the sill, the lintel and the wall's top, nothing between.
    assert_eq!(heights.len(), 4, "{heights:?}");
    assert!(heights[2] - heights[1] > WALL_HEIGHT * 0.3);
}

#[test]
fn battlements_stand_over_the_top_storey_only() {
    let mut level = yard_with_wall();
    for x in -5..=5 {
        level.set(x, 1, Cell::Air);
    }
    let seen = all_of(&level);
    let top = casting(&level, &seen);
    assert!(height_at(&corners(&top), (0, 0)) > WALL_HEIGHT);
    let under = Casting {
        above: Above::Unknown,
        ..casting(&level, &seen)
    };
    assert_eq!(height_at(&corners(&under), (0, 0)), WALL_HEIGHT);
}

#[test]
fn fences_cast_low() {
    let mut level = yard_with_wall();
    level.set(3, 3, Cell::Fence);
    let seen = all_of(&level);
    let height = height_at(&corners(&casting(&level, &seen)), (3, 3));
    assert!(height > 0.0 && height < WALL_HEIGHT, "{height}");
}

#[test]
fn a_town_building_casts_whole_with_its_roof_once_seen() {
    use shared::dungeon::RoomId;
    use shared::site::{BuildingKind, Rect as CellRect, RoofKind, WallKind};
    let look = BuildingLook {
        id: 0,
        kind: BuildingKind::Bank,
        walls: WallKind::Stone,
        roof: RoofKind::SlateTiles,
        rects: vec![CellRect {
            x: -2,
            y: -2,
            width: 4,
            height: 4,
        }],
        door: (0, 1),
        faces: (0, 1),
    };
    let mut level = yard_with_wall();
    for y in -2..2 {
        for x in -2..2 {
            level.set(x, y, Cell::Wall);
            level.set_room(x, y, Some(RoomId(0)));
        }
    }
    let buildings = [look];
    let none = Sight::new(&level);
    let mut seen = Sight::new(&level);
    seen.insert(-2, -2);
    let town = |seen| Casting {
        buildings: &buildings,
        ..casting(&level, seen)
    };
    assert!(corners(&town(&none)).is_empty(), "nobody has seen it");
    // Drawn whole once any of it is seen, so its shadow is whole too.
    let corners = corners(&town(&seen));
    assert!(height_at(&corners, (1, 1)) > WALL_HEIGHT);
    assert!(height_at(&corners, (-1, -1)) > WALL_HEIGHT);
}
