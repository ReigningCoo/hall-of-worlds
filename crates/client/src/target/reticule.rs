//! The target ring: black with a white edge, on the ground round the target's
//! feet and turning slowly (owner, 2026-12-23). It is drawn on the ground's
//! own triangles (`view3d::RingGround`), so it lies on every bump.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use super::ring::Ring;
use super::ring_material::RingMaterial;
use crate::common::Preferences;
use crate::view3d::{RingCorner, RingGround, TokenView};

/// How high over the ground it lies, in 3D units: over the soft patches
/// there (`dungeon_map`'s `ground_shade`), so they never darken it.
const LIFT: f32 = 0.7;

/// The ring, and what it was last made for.
#[derive(Component, Default)]
pub(super) struct Reticule {
    look: Option<(f32, bool)>,
    corners: Vec<RingCorner>,
}

/// Makes the reticule, hidden until there is a target in sight.
pub(super) fn spawn_reticule(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RingMaterial>>,
) {
    commands.spawn((
        Reticule::default(),
        Mesh3d(meshes.add(ring_mesh(&[], Vec3::ZERO))),
        MeshMaterial3d(materials.add(RingMaterial::default())),
        NotShadowCaster,
        NoFrustumCulling,
        Transform::default(),
        Visibility::Hidden,
    ));
}

/// Draws the ring round the target's feet while it can be seen, as big as its
/// circle (it holds still with Reduce Motion), and hides it otherwise.
#[allow(clippy::type_complexity)]
pub(super) fn place_reticule(
    (ground, preferences): (Res<RingGround>, Res<Preferences>),
    views: Query<(&TokenView, &InheritedVisibility), Without<Reticule>>,
    reticule: Single<(
        &mut Reticule,
        &Mesh3d,
        &MeshMaterial3d<RingMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RingMaterial>>,
) {
    let (mut reticule, mesh, material, mut transform, mut visibility) = reticule.into_inner();
    let seen = (ground.view)
        .and_then(|view| views.get(view).ok())
        .filter(|(_, shown)| shown.get() && !ground.corners.is_empty());
    let Some((view, _)) = seen else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    transform.set_if_neq(Transform::from_translation(ground.feet));
    let look = (view.ring_radius(), preferences.graphics.reduce_motion);
    if reticule.look != Some(look)
        && let Some(mut material) = materials.get_mut(&material.0)
    {
        *material = RingMaterial::new(Ring::round(look.0), look.1);
        reticule.look = Some(look);
    }
    // The mesh only when it or its ground moved.
    if reticule.corners != ground.corners
        && let Some(mut mesh) = meshes.get_mut(&mesh.0)
    {
        *mesh = ring_mesh(&ground.corners, ground.feet);
        reticule.corners.clone_from(&ground.corners);
    }
}

/// The ground's triangles from the `feet`, just over the ground.
fn ring_mesh(corners: &[RingCorner], feet: Vec3) -> Mesh {
    let lifted = |corner: &RingCorner| (corner.at - feet + Vec3::Y * LIFT).to_array();
    let positions: Vec<[f32; 3]> = corners.iter().map(lifted).collect();
    let from: Vec<[f32; 2]> = corners.iter().map(|c| c.from.to_array()).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, from)
}
