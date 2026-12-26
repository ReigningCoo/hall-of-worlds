//! A model's meshes: each piece (faceted, or smooth) with its body parts, and the whole as one
//! smooth surface for the outline and the x-ray; every vertex weighted to the joints
//! it moves with (`weights.rs`).

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use super::super::body::{Shaped, Triangle, WingShare, mesh_with};
use super::bones::Bones;
use super::weights::{Weigher, Weights, rigid};
use crate::common::ATTRIBUTE_BODY_PART;

/// Points every mesh of a model gets a triangle of no size at, so all have the same
/// bounds, reaching far below the ground. Bevy sorts what it draws with see-through
/// things by the middle of each mesh's bounds: a model's meshes then sort together, and
/// as further than anything really there, so they are drawn before every see-through
/// wall, water and memory, which blend over them where they are in front (`view3d`'s
/// `model`). Skinning leaves these bounds as built (no `DynamicSkinnedMeshBounds`).
pub(super) type Bounds = [Vec3; 3];

/// Only the graphics card keeps a model's meshes: nothing reads them once they are
/// built, and a copy of a room full of people in main memory too is hundreds of
/// megabytes.
const USAGE: RenderAssetUsages = RenderAssetUsages::RENDER_WORLD;

/// How far below the ground a model's bounds reach, in millimetres: well past the far
/// end of the camera's view, looking down at its lowest tilt.
const SUNK: f32 = 2.0e6;

/// The bounds for these triangles.
pub(super) fn bounds_of<'a>(triangles: impl Iterator<Item = &'a Triangle>) -> Bounds {
    let [low, high] = triangles.flatten().fold(
        [Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)],
        |[low, high], corner| [low.min(*corner), high.max(*corner)],
    );
    let middle = (low + high) / 2.0;
    [low, high, Vec3::new(middle.x, -SUNK, middle.z)]
}

/// What a piece's points move with: their places, their places but never the
/// forearms or hands (a worn piece's body and skirt), or one joint for all of them.
#[derive(Clone, Copy)]
pub(super) enum Moves {
    ByPlace,
    Body,
    /// By place, but never the legs: the arms and what is worn on them.
    Arms,
    With(usize),
}

impl Moves {
    fn weights(self, weigher: &Weigher, at: Vec3) -> Weights {
        match self {
            Moves::ByPlace => weigher.at(at),
            Moves::Body => weigher.body_at(at),
            Moves::Arms => weigher.arms_at(at),
            Moves::With(joint) => rigid(joint),
        }
    }
}

/// A piece's mesh, faceted or smooth as its picture's, each corner tagged with the body part
/// it is on and weighted to the joints it moves with.
pub(super) fn part_mesh(
    shaped: &Shaped,
    moves: Moves,
    bones: &Bones,
    weigher: &Weigher,
    bounds: Bounds,
) -> Mesh {
    let mut triangles = shaped.triangles.clone();
    let real = triangles.len() * 3;
    triangles.extend(bounds.map(|corner| [corner; 3]));
    let triangles = &triangles;
    let mut normals = shaped.normals.clone();
    if !normals.is_empty() {
        normals.extend([[Vec3::Z; 3]; 3]);
    }
    // A whole triangle is tagged by its middle, so the flash colours whole faces.
    let parts: Vec<u32> = triangles
        .iter()
        .flat_map(|[a, b, c]| {
            let middle = (*a + *b + *c) / 3.0;
            let part = match moves {
                // A hand by the thigh is still the hand.
                Moves::Arms => weigher.arm_part(middle),
                _ => bones.part_at(middle),
            };
            [part; 3]
        })
        .collect();
    let (joints, weights): (Vec<[u16; 4]>, Vec<[f32; 4]>) = (triangles.iter().flatten())
        .enumerate()
        .map(|(at, corner)| match shaped.shares.get(at / 3) {
            Some(shares) => weigher.on_wing(&shares[at % 3]),
            None if at < real => moves.weights(weigher, *corner),
            // The bounds' corners stay with the root.
            None => rigid(0),
        })
        .unzip();
    let mut mesh = mesh_with(triangles, &normals);
    if !shaped.colours.is_empty() {
        let mut colours = shaped.painted();
        colours.resize(triangles.len() * 3, [1.0; 4]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
    let mut mesh = mesh
        .with_inserted_attribute(ATTRIBUTE_BODY_PART, parts)
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
    // Triangles of a smooth piece meet in corners alike in everything: each kept once,
    // it takes a fraction of the memory. A faceted piece shares next to none.
    if !shaped.normals.is_empty()
        && let Err(error) = mesh.merge_duplicate_vertices()
    {
        warn!("a model's corners were left unshared: {error}");
    }
    mesh.asset_usage = USAGE;
    mesh
}

/// How finely corners are matched up, in millimetres: corners closer than this are
/// one, so the surface is closed where pieces were built from the same points.
const WELD: f32 = 0.5;

/// What of a piece the whole surface is made of.
#[derive(Clone, Copy)]
pub(super) struct Covering<'a> {
    pub(super) triangles: &'a [Triangle],
    pub(super) moves: Moves,
    /// Those of a bird's wings (`Shaped::shares`).
    pub(super) shares: &'a [[WingShare; 3]],
    /// Its own ways out, if it has any.
    pub(super) normals: &'a [[Vec3; 3]],
}

/// What keeps a corner from being joined with another in its place: the joints it moves
/// with, and the second's share in hundredths, if not its place's.
type Rigid = Option<([u16; 4], u32)>;

/// Every triangle of these pieces as one surface, corners that meet joined (never a
/// rigid piece's with another's), with normals smoothed across them: grown along
/// those, it stays whole (`view3d`'s outline).
pub(super) fn hull_mesh(pieces: &[Covering], weigher: &Weigher, bounds: Bounds) -> Mesh {
    let mut index: HashMap<([i32; 3], Rigid), u32> = HashMap::new();
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut weights: Vec<Weights> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for &Covering {
        triangles,
        moves,
        shares,
        normals: outs,
    } in pieces
    {
        // Bending ones join whatever way they bend: they weigh alike where they meet,
        // away from the forearms and hands.
        let with = match moves {
            Moves::ByPlace | Moves::Body | Moves::Arms => None,
            Moves::With(joint) => Some(([joint as u16, 0, 0, 0], 0)),
        };
        for (at, triangle) in triangles.iter().enumerate() {
            let shares = shares.get(at);
            // Its size and way out, together: bigger faces count for more.
            let facing = (triangle[1] - triangle[0]).cross(triangle[2] - triangle[0]);
            if facing.length_squared() < 1e-6 {
                continue;
            }
            // Part of a wing folded over itself faces the other way until it is open: its
            // points know which way out it is then.
            let over = shares.is_some()
                && (outs.get(at)).is_some_and(|out| facing.dot(out.iter().sum()) < 0.0);
            let facing = if over { -facing } else { facing };
            for (nth, corner) in triangle.iter().enumerate() {
                let on_wing = shares.map(|shares| weigher.on_wing(&shares[nth]));
                let with = match on_wing {
                    Some((joints, by)) => Some((joints, (by[1] * 100.0) as u32)),
                    None => with,
                };
                let key = ((*corner / WELD).round().as_ivec3().to_array(), with);
                let at = *index.entry(key).or_insert_with(|| {
                    positions.push(corner.to_array());
                    normals.push(Vec3::ZERO);
                    weights.push(on_wing.unwrap_or_else(|| moves.weights(weigher, *corner)));
                    positions.len() as u32 - 1
                });
                normals[at as usize] += facing;
                indices.push(at);
            }
        }
    }
    for corner in bounds {
        positions.push(corner.to_array());
        normals.push(Vec3::Y);
        weights.push(rigid(0));
        let at = positions.len() as u32 - 1;
        indices.extend([at; 3]);
    }
    let normals: Vec<[f32; 3]> = normals
        .into_iter()
        .map(|normal| normal.normalize_or(Vec3::Y).to_array())
        .collect();
    let (joints, weights): (Vec<[u16; 4]>, Vec<[f32; 4]>) = weights.into_iter().unzip();
    Mesh::new(PrimitiveTopology::TriangleList, USAGE)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
        .with_inserted_indices(Indices::U32(indices))
}
