//! Trunks and tall furniture in the scene (shadows plan PR 6): each of
//! `dungeon_map::LampBlockers` as a black rectangle, stopping lamps as a wall
//! does, at least a probe wide, as the light can't show anything finer. The
//! colours' picture takes a copy in their own colours, for bounces.
//!
//! Their alpha tells them from walls, and whether they stand under the sky
//! (`things.wesl`): a probe inside a thing starts its rays from the thing's
//! edge and keeps the sky's light, so nothing's top, nor the ground at its
//! foot, goes dark.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::areas::AreaMaterial;
use super::{ALBEDO_LAYER, SCENE_LAYER};
use crate::dungeon_map::radiance_floors::{Blocker, LampBlockers, ProbeGrid};

/// A thing's alpha in the scene, under a roof and under the sky: over 0.5,
/// so it blocks, and under a wall's 1. `things.wesl` knows them.
const ROOFED_ALPHA: f32 = 0.6;
const SKY_ALPHA: f32 = 0.8;

/// The blockers' meshes and the least width they were built for.
#[derive(Resource)]
pub(super) struct BlockerShape {
    mesh: Handle<Mesh>,
    /// The same rectangles in their own colours.
    coloured: Handle<Mesh>,
    built_for: Option<f32>,
}

/// Spawns the blockers' two entities (one blocking, one in their colours).
pub(super) fn spawn_blockers(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<AreaMaterial>,
) {
    let mesh = meshes.add(Rectangle::new(0.0, 0.0));
    let coloured = meshes.add(Rectangle::new(0.0, 0.0));
    let material = materials.add(AreaMaterial::default());
    for (mesh, layer) in [(&mesh, SCENE_LAYER), (&coloured, ALBEDO_LAYER)] {
        commands.spawn((
            Mesh2d(mesh.clone()),
            MeshMaterial2d(material.clone()),
            Transform::default(),
            RenderLayers::layer(layer),
        ));
    }
    commands.insert_resource(BlockerShape {
        mesh,
        coloured,
        built_for: None,
    });
}

/// Builds the meshes again when what blocks or the probes' spacing changes.
pub(super) fn rebuild_blockers(
    (blockers, grid): (Res<LampBlockers>, Res<ProbeGrid>),
    mut shape: ResMut<BlockerShape>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(placed) = grid.0 else {
        return;
    };
    let least = placed.spacing();
    if shape.built_for == Some(least) && !blockers.is_changed() {
        return;
    }
    shape.built_for = Some(least);
    let black = |it: &Blocker| {
        let alpha = if it.under_sky {
            SKY_ALPHA
        } else {
            ROOFED_ALPHA
        };
        [0.0, 0.0, 0.0, alpha]
    };
    let own = |it: &Blocker| it.colour.extend(1.0).to_array();
    for (handle, mesh) in [
        (&shape.mesh, mesh_of(&blockers.0, least, black)),
        (&shape.coloured, mesh_of(&blockers.0, least, own)),
    ] {
        if let Some(mut stored) = meshes.get_mut(handle) {
            *stored = mesh;
        }
    }
}

/// Every blocker as a rectangle in the scene's 2D places, at least `least`
/// each way, coloured by `colour`.
fn mesh_of(blockers: &[Blocker], least: f32, colour: impl Fn(&Blocker) -> [f32; 4]) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(blockers.len() * 4);
    let mut colours = Vec::with_capacity(blockers.len() * 4);
    let mut indices = Vec::with_capacity(blockers.len() * 6);
    for blocker in blockers {
        let middle = (blocker.low + blocker.high) / 2.0;
        let half = ((blocker.high - blocker.low) / 2.0).max(Vec2::splat(least / 2.0));
        let (a, b) = (middle - half, middle + half);
        let first = positions.len() as u32;
        for (x, z) in [(a.x, a.y), (b.x, a.y), (b.x, b.y), (a.x, b.y)] {
            positions.push([x, -z, 0.0]);
            colours.push(colour(blocker));
        }
        indices.extend([0, 2, 1, 0, 3, 2].map(|i| first + i));
    }
    let count = positions.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests;
