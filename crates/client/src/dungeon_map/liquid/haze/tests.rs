use bevy::mesh::VertexAttributeValues;
use shared::dungeon::{Cell, Level, Sight};

use super::*;

/// A floor room 4 × 3 with lava at (1, 1) and (2, 1), and a wall east of
/// the second.
fn pool() -> Level {
    let mut level = Level::new(0, 0, 5, 3);
    for y in 0..3 {
        for x in 0..5 {
            level.set(x, y, Cell::Floor);
        }
    }
    level.set(1, 1, Cell::Lava);
    level.set(2, 1, Cell::Lava);
    level.set(3, 1, Cell::Wall);
    level
}

fn seeing(level: &Level, cells: &[(i64, i64)]) -> Sight {
    let mut sight = Sight::new(level);
    for &(x, y) in cells {
        sight.insert(x, y);
    }
    sight
}

/// Each vertex's strength.
fn strengths(mesh: &Mesh) -> Vec<f32> {
    match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(uvs)) => uvs.iter().map(|uv| uv[0]).collect(),
        _ => panic!("no strengths"),
    }
}

/// Two lava cells in sight: two tops, and sides all round but against the
/// wall and between them (six).
#[test]
fn tops_and_sides_round_lava_in_sight() {
    let level = pool();
    let sight = seeing(&level, &[(1, 1), (2, 1), (0, 0)]);
    let mesh = sheet(&level, &sight, &DrawnGround::default()).expect("haze");
    assert_eq!(mesh.count_vertices(), (2 + 5) * 4);
    let strengths = strengths(&mesh);
    assert_eq!(strengths.iter().filter(|&&s| s == 1.0).count(), 5 * 2);
    assert_eq!(
        strengths.iter().filter(|&&s| s == TOP).count(),
        2 * 4 + 5 * 2
    );
}

/// Lava out of sight (remembered or never seen) has none, and lava in sight
/// beside it ends with a side there.
#[test]
fn only_lava_in_sight() {
    let level = pool();
    assert!(sheet(&level, &seeing(&level, &[(0, 0)]), &DrawnGround::default()).is_none());
    let mesh = sheet(&level, &seeing(&level, &[(2, 1)]), &DrawnGround::default()).expect("haze");
    // One top, and sides north, south and west (the wall is east).
    assert_eq!(mesh.count_vertices(), (1 + 3) * 4);
}

/// The top stands a cell over the floor.
#[test]
fn top_is_a_cell_up() {
    let level = pool();
    let mesh = sheet(&level, &seeing(&level, &[(1, 1)]), &DrawnGround::default()).expect("haze");
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions");
    };
    let highest = positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
    let lowest = positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    assert_eq!((lowest, highest), (0.0, HEIGHT));
}
