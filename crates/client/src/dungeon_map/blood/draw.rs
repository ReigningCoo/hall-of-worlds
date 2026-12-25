//! The spots' one mesh under the scene, built again whenever they change, the
//! ground changes, or a little time has gone (they fade by the server's
//! action clock), with the plants' sight-cut material made see-through and
//! lit as the ground is (`lit_as_ground`).

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::DungeonScene;
use super::super::herbs::HerbMaterials;
use super::super::lit_as_ground::LitAsGround;
use super::super::sight_lines::SurfaceMaterial;
use super::news::BloodSpots;
use super::shape::spots_mesh;
use crate::common::{DrawnGround, ServerTick};

/// How often the mesh is built again as the spots fade, in seconds.
const FADE_EVERY: f64 = 0.5;

/// The mesh of every spot.
#[derive(Component)]
pub(super) struct BloodPart;

/// Spawns the (empty, hidden) spots under the scene, in a copy of the plants'
/// fill (unlit, cut at the edge of sight) that blends.
pub(super) fn spawn(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    herbs: Res<HerbMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut lit: ResMut<LitAsGround>,
) {
    let mut material = materials
        .get(&herbs.fill)
        .cloned()
        .expect("the plants' fill is made with the scene");
    material.base.alpha_mode = AlphaMode::Blend;
    let material = materials.add(material);
    lit.0.push(material.clone());
    commands.entity(*scene).with_child((
        BloodPart,
        Mesh3d(meshes.add(Mesh::from(Cuboid::from_length(0.0)))),
        MeshMaterial3d(material),
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
    ));
}

/// Every frame on a level: forgets faded spots, and builds the mesh again when
/// anything changed or `FADE_EVERY` has gone.
pub(super) fn draw_blood(
    mut blood: ResMut<BloodSpots>,
    ground: Res<DrawnGround>,
    (tick, time): (Res<ServerTick>, Res<Time>),
    part: Single<(&Mesh3d, &mut Visibility), With<BloodPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut built: Local<f64>,
) {
    let elapsed = time.elapsed_secs_f64();
    let Some(now) = tick.now(elapsed) else {
        return;
    };
    let before = blood.spots.len();
    blood
        .spots
        .retain(|spot| ((spot.made + spot.lasts) as f64) > now);
    let faded = blood.spots.len() != before;
    let due = !blood.spots.is_empty() && elapsed - *built >= FADE_EVERY;
    if !(blood.changed || faded || due || ground.is_changed()) {
        return;
    }
    blood.changed = false;
    *built = elapsed;
    let (mesh, mut visibility) = part.into_inner();
    visibility.set_if_neq(if blood.spots.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    if !blood.spots.is_empty()
        && let Some(mut stored) = meshes.get_mut(&mesh.0)
    {
        *stored = spots_mesh(&blood.spots, &ground, now);
    }
}
