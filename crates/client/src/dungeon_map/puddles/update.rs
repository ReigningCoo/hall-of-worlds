//! Spawning the patches' mesh, rebuilding it when what is in sight changes,
//! and the ground's wetness for the shader once a game minute.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::daylight::OutsideLight;
use super::super::{DungeonScene, Shown};
use super::material::{GroundParams, PuddleMaterial};
use super::patches::{can_lie_on, patches, patches_mesh};
use super::wetness::wetness;
use crate::common::{
    CurrentDungeon, CurrentWorld, DrawnGround, Lightning, ServerClock, WorldReturn,
};

/// The mesh of patches on the outside cells in sight.
#[derive(Component)]
pub(super) struct PuddlePart;

/// Spawns the (empty, hidden) patches under the scene.
pub(super) fn spawn(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PuddleMaterial>>,
) {
    commands.entity(*scene).with_child((
        PuddlePart,
        Mesh3d(meshes.add(Mesh::from(Cuboid::from_length(0.0)))),
        MeshMaterial3d(materials.add(PuddleMaterial {
            params: GroundParams::default(),
        })),
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
    ));
}

/// What `update` keeps between frames.
#[derive(Default)]
pub(super) struct Kept {
    /// The outside cells in sight the mesh was last built for.
    cells: Vec<(i64, i64)>,
    /// What was in sight then (`Shown::looks`).
    looks: Option<u64>,
    /// The game minute and place the wetness was last worked out for.
    worked_out: Option<(i64, i64, i64)>,
    /// What it came to: puddles and snow.
    ground: (f32, f32),
}

/// Every frame: when what is in sight changed, patches on the outside cells in
/// it; once a game minute, how wet and snowy the ground is; and the light.
#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    clock: Res<ServerClock>,
    world: Option<Res<CurrentWorld>>,
    place: Res<WorldReturn>,
    dungeon: Res<CurrentDungeon>,
    shown: Res<Shown>,
    (outside_light, lightning): (Res<OutsideLight>, Res<Lightning>),
    ground: Res<DrawnGround>,
    part: Single<(&Mesh3d, &MeshMaterial3d<PuddleMaterial>, &mut Visibility), With<PuddlePart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PuddleMaterial>>,
    mut kept: Local<Kept>,
) {
    let Some(world) = world else {
        return;
    };
    let (mesh, material, mut visibility) = part.into_inner();

    let seen_anew = kept.looks != Some(shown.looks) || dungeon.is_changed();
    if (seen_anew || ground.is_changed())
        && let Some(sight) = &shown.sight
    {
        kept.looks = Some(shown.looks);
        let level = &dungeon.level;
        let (min_x, min_y, width, height) = level.bounds();
        let mut cells = Vec::new();
        for y in min_y..min_y + height {
            for x in min_x..min_x + width {
                if can_lie_on(level.cell(x, y))
                    && sight.is_seen(x, y)
                    && dungeon.known.is_seen(x, y)
                {
                    cells.push((x, y));
                }
            }
        }
        if cells != kept.cells || ground.is_changed() {
            let found = patches(&cells, &ground);
            visibility.set_if_neq(if found.is_empty() {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            if !found.is_empty()
                && let Some(mut stored) = meshes.get_mut(&mesh.0)
            {
                *stored = patches_mesh(&found, &ground);
            }
            kept.cells = cells;
        }
    }

    // Nothing in sight: nothing to keep up.
    if kept.cells.is_empty() {
        return;
    }
    let (x, y) = (place.0.x, place.0.y);
    let hours = clock.hours();
    let minute = (hours * 60.0).floor() as i64;
    if kept.worked_out != Some((minute, x, y)) {
        kept.worked_out = Some((minute, x, y));
        // As `rain.rs` works them out, so it matches the rain falling.
        let temperature = world.climate.sample(x, y, world.params.sea_level);
        let now = wetness(
            |at| world.weather.sample(x, y, at).rain,
            hours,
            temperature.temperature,
        );
        kept.ground = (now.wet, now.snow);
    }
    let params = GroundParams {
        wet: kept.ground.0,
        snow: kept.ground.1,
        spare: 0.0,
        spare_2: 0.0,
        light: outside_light.lit_in(lightning.0).extend(1.0),
    };
    let stored = materials.get(&material.0).map(|m| m.params);
    if stored.is_some_and(|stored| !stored.looks_like(&params))
        && let Some(mut material) = materials.get_mut(&material.0)
    {
        material.params = params;
    }
}
