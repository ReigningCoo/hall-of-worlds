use bevy::prelude::*;
use shared::dungeon::{Cell, RoomId};
use shared::dungeon::{Level, Sight};
use shared::site::Rect as CellRect;
use shared::site::{BuildingKind, BuildingLook, RoofKind, WallKind};
use std::collections::BTreeSet;

use super::super::mesh::{Built, Surface};
use super::super::mesh::{LightGrid, View, build};
use super::super::theme::Shape;
use super::*;

/// A stone building in the middle of a road.
fn town() -> (Level, Vec<BuildingLook>) {
    let mut level = Level::new(0, 0, 11, 11);
    for y in 0..11 {
        for x in 0..11 {
            level.set(x, y, Cell::Cobblestone);
        }
    }
    for y in 3..8 {
        for x in 3..8 {
            level.set(x, y, Cell::Wall);
            level.set_room(x, y, Some(RoomId(0)));
        }
    }
    let look = BuildingLook {
        id: 0,
        kind: BuildingKind::Bank,
        walls: WallKind::Stone,
        roof: RoofKind::SlateTiles,
        rects: vec![CellRect {
            x: 3,
            y: 3,
            width: 5,
            height: 5,
        }],
        door: (5, 7),
        faces: (0, 1),
    };
    level.set(5, 7, Cell::BuildingDoor);
    (level, vec![look])
}

/// Every wall face, on any side, shows the building's own walls: their
/// texture, with only the door from the atlas.
#[test]
fn all_sides_of_a_building_use_its_wall_picture() {
    let (level, buildings) = town();
    let mut sight = Sight::new(&level);
    sight.add_view(&level, 9, 9, None);
    let view = View {
        cell: (9, 9),
        sight: sight.clone(),
    };
    let light = LightGrid::filled(&level, Vec3::ONE);
    let camera = Vec3::new(1000.0, 800.0, 1000.0);
    let meshes = build(
        &level,
        &[view],
        &sight,
        &sight,
        &light,
        &[],
        &buildings,
        &BTreeSet::new(),
        &[],
        camera,
        Shape::Built,
        &Sight::new(&level),
        None,
    );
    for kind in WallKind::ALL {
        let drawn = meshes.has_solid[Surface::Built(Built::of_walls(kind)).index()];
        assert_eq!(drawn, kind == WallKind::Stone, "{kind:?}");
    }
    let mesh = &meshes.solid[Surface::Town.index()];
    let normals = mesh
        .attribute(Mesh::ATTRIBUTE_NORMAL)
        .and_then(|v| v.as_float3())
        .unwrap();
    let bevy::mesh::VertexAttributeValues::Float32x2(uvs) =
        mesh.attribute(Mesh::ATTRIBUTE_UV_0).unwrap()
    else {
        panic!("no picture coordinates");
    };
    let door_tile = FIRST_DOOR_TILE + BuildingKind::Bank as usize;
    let (door_low, door_high) = (atlas_uv(door_tile, 0.0, 0.0), atlas_uv(door_tile, 1.0, 1.0));
    let inside = |uv: &[f32; 2], low: [f32; 2], high: [f32; 2]| {
        (low[0]..=high[0]).contains(&uv[0]) && (low[1]..=high[1]).contains(&uv[1])
    };
    let mut sides = 0;
    for (normal, uv) in normals.iter().zip(uvs) {
        if normal[1] == 0.0 {
            sides += 1;
            assert!(inside(uv, door_low, door_high), "{normal:?}: {uv:?}");
        }
    }
    assert!(sides > 0);
}

/// How many of a mesh's vertices face `normal`.
fn facing(mesh: &Mesh, normal: [f32; 3]) -> usize {
    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        .and_then(|v| v.as_float3())
        .map_or(0, |normals| {
            normals.iter().filter(|&&n| n == normal).count()
        })
}

/// Someone level with a building's south face, beside it, sees the street in
/// front of it, so the face is drawn lit (and copied into memory): the mask
/// shows whichever is right there. Once it went into memory alone, the mask
/// hid that, and the face went black.
#[test]
fn a_face_level_with_the_viewer_is_lit_and_remembered() {
    let (level, buildings) = town();
    let mut sight = Sight::new(&level);
    sight.add_view(&level, 9, 7, None);
    let view = View {
        cell: (9, 7),
        sight: sight.clone(),
    };
    let light = LightGrid::filled(&level, Vec3::ONE);
    // From the south, so south faces face the camera.
    let camera = Vec3::new(9.5 * 24.0, 800.0, 2000.0);
    let meshes = build(
        &level,
        &[view],
        &sight,
        &sight,
        &light,
        &[],
        &buildings,
        &BTreeSet::new(),
        &[],
        camera,
        Shape::Built,
        &Sight::new(&level),
        None,
    );
    let walls = Surface::Built(Built::of_walls(WallKind::Stone)).index();
    assert!(facing(&meshes.solid[walls], [0.0, 0.0, 1.0]) > 0);
    assert!(facing(&meshes.memory[walls], [0.0, 0.0, 1.0]) > 0);
}
