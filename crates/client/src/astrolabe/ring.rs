//! The golden ring the crystal is set in, and the crystal's own flat face.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::TAU;

use super::shape::{BLACK, GOLD, Shape};
use super::wedge::Front;
use crate::dungeon_map::CELL_SIZE;

/// The crystal's middle on the front, and its radius, in cells.
pub(super) const MIDDLE: Vec2 = Vec2::new(0.0, 0.83);
pub(super) const RADIUS: f32 = 0.32;
/// How far the crystal's face stands off the stone.
const FACE: f32 = 0.012;
/// Corners round it.
const ROUND: u32 = 48;
/// The ring's section, from the stone outside it to the crystal: how far out,
/// and how far off the stone.
const SECTION: [(f32, f32); 4] = [
    (0.385, 0.0),
    (0.371, 0.036),
    (0.34, 0.036),
    (RADIUS - 0.004, FACE + 0.002),
];
/// Black lines round its outside and inside: from, to and how far off.
const LINES: [(f32, f32, f32); 2] = [(0.375, 0.4, 0.004), (RADIUS - 0.018, RADIUS, FACE + 0.004)];

fn way(corner: u32) -> Vec2 {
    Vec2::from_angle(corner as f32 / ROUND as f32 * TAU)
}

pub(super) fn build(shape: &mut Shape) {
    let front = Front::new();
    let flat = |way: Vec2| front.at(way, 0.0) - front.at(Vec2::ZERO, 0.0);
    let bands = SECTION.windows(2).map(|pair| (pair[0], pair[1], GOLD));
    let lines = LINES.map(|(from, to, off)| ((to, off), (from, off), BLACK));
    for (outer, inner, colour) in bands.chain(lines) {
        for corner in 0..ROUND {
            let (one, next) = (way(corner), way(corner + 1));
            let at = |way: Vec2, (out, off): (f32, f32)| front.at(MIDDLE + way * out, off);
            let corners = [
                at(one, outer),
                at(next, outer),
                at(next, inner),
                at(one, inner),
            ];
            // Leaning out by how the section falls away.
            let (in_, up) = (outer.0 - inner.0, inner.1 - outer.1);
            let out = flat((one + next) / 2.0);
            let normal = (out * up + front.normal * in_).normalize();
            shape.face(&corners, normal, colour);
        }
    }
}

/// The crystal's face, its picture coordinates from its middle, 1 at its edge.
pub(super) fn crystal() -> Mesh {
    let front = Front::new();
    let around = || (0..ROUND).map(way);
    let spots: Vec<Vec2> = std::iter::once(Vec2::ZERO).chain(around()).collect();
    let positions: Vec<Vec3> = (spots.iter())
        .map(|&spot| front.at(MIDDLE + spot * RADIUS, FACE) * CELL_SIZE)
        .collect();
    let normals = vec![front.normal; spots.len()];
    let coords: Vec<[f32; 2]> = spots.iter().map(Vec2::to_array).collect();
    let indices = (0..ROUND)
        .flat_map(|corner| [0, corner + 1, (corner + 1) % ROUND + 1])
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, coords)
    .with_inserted_indices(Indices::U32(indices))
}
