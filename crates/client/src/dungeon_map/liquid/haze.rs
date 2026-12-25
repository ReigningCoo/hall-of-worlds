//! Heat haze over lava (owner, 2026-12-11): a sheet a cell high over every
//! lava cell in sight, through which what is behind (walls, creatures, the
//! lava itself) shimmers as ripples rise (`haze.wesl`). Its material is
//! transmissive, so Bevy copies the screen once a frame while it is drawn
//! and the shader reads that copy, bent; what is blended (water, memory,
//! see-through walls) isn't in the copy, so it shows unbent. Never over
//! remembered lava, and gone under Reduce Motion (owner: no animation).

mod sheet;

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::sight_lines::{MaskSide, SightMask, SurfaceMaterial};
use super::super::{CELL_SIZE, Shown};
use crate::common::{CurrentDungeon, DrawnGround, Preferences};

use sheet::sheet;

/// How high the haze rises over the floor, in world units.
const HEIGHT: f32 = CELL_SIZE;
/// How strong the haze is on its top (1 at the lava): it fades upward.
const TOP: f32 = 0.5;
/// How far what is behind is bent at most, in world units.
const BEND: f32 = 0.7;

/// The haze's mesh.
#[derive(Component)]
pub(in crate::dungeon_map) struct HazePart {
    /// Whether the mesh has anything in it.
    has: bool,
}

/// Adds the haze's (empty) mesh under the scene, with its transmissive
/// material cut by `mask`.
pub(in crate::dungeon_map) fn spawn_haze(
    commands: &mut Commands,
    scene: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SurfaceMaterial>,
    mask: Handle<Image>,
) {
    let mut extension = SightMask::new(mask, MaskSide::InSight);
    extension.set_haze(BEND);
    let material = materials.add(SurfaceMaterial {
        base: StandardMaterial {
            // Read by Bevy as "draw it after everything solid, with a copy
            // of the screen": the shader draws the rest itself.
            specular_transmission: 1.0,
            unlit: true,
            cull_mode: None,
            ..default()
        },
        extension,
    });
    commands.entity(scene).with_child((
        HazePart { has: false },
        Mesh3d(meshes.add(Mesh::from(Cuboid::from_length(0.0)))),
        MeshMaterial3d(material),
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
    ));
}

/// Builds the haze again whenever what is seen, the cells or the ground change, and
/// shows it only while it has something and motion isn't reduced.
pub(in crate::dungeon_map) fn update_haze(
    shown: Res<Shown>,
    dungeon: Res<CurrentDungeon>,
    ground: Res<DrawnGround>,
    preferences: Res<Preferences>,
    part: Single<(&mut HazePart, &Mesh3d, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut looks: Local<Option<u64>>,
) {
    let (mut part, mesh, mut visibility) = part.into_inner();
    if *looks != Some(shown.looks) || dungeon.is_changed() || ground.is_changed() {
        *looks = Some(shown.looks);
        let built = shown
            .sight
            .as_ref()
            .and_then(|sight| sheet(&dungeon.level, sight, &ground));
        part.has = built.is_some();
        if let Some(built) = built
            && let Some(mut stored) = meshes.get_mut(&mesh.0)
        {
            *stored = built;
        }
    }
    let show = part.has && !preferences.graphics.reduce_motion;
    visibility.set_if_neq(if show {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests;
