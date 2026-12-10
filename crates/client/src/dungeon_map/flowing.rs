//! Starting and stopping the lit liquids moving (`liquid.wesl`): water's
//! ripples and lava's crust drift where still and follow the slope where it
//! runs (`mesh::flow`). The shader keeps the time itself (from Bevy's
//! globals), so the material changes only when moving starts or stops:
//! changing it every frame made the web build make new buffers every frame.
//! Still with Reduce Motion (owner); memory is always still.

use bevy::prelude::*;

use super::mesh::Surface;
use super::parts::SurfaceMaterials;
use super::sight_lines::SurfaceMaterial;
use crate::common::Preferences;

/// The surfaces that move.
const MOVING: [Surface; 4] = [
    Surface::Water,
    Surface::Lava,
    Surface::MurkyWater,
    Surface::Mud,
];

/// Starts or stops the lit liquids moving.
pub(super) fn run_flow(
    preferences: Res<Preferences>,
    surfaces: Res<SurfaceMaterials>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let flowing = !preferences.graphics.reduce_motion;
    for surface in MOVING {
        let handle = &surfaces.solid[surface.index()];
        let current = materials.get(handle).map(|m| m.extension.flowing());
        if current.is_some_and(|now| now != flowing)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.extension.set_flowing(flowing);
        }
    }
}
