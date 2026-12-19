//! Seen mills' sails turning (owner, 2026-12-19): their own small mesh,
//! built again each frame at an angle from the clock, about a turn in
//! `TURN_SECONDS`, each mill offset by its id. Still under Graphics' Reduce
//! Motion. On the town's fading surface's materials (in sight, and in the
//! way), so they are cut by the sight mask as the rest of the town is.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::f32::consts::TAU;

use super::super::super::mesh::{Builder, Surface};
use super::super::super::walls::Layer;
use super::super::super::{DungeonScene, Shown, SurfaceMaterials};
use super::sails::draw_sails;
use crate::common::{GameView, Preferences};

/// Seconds for a whole turn of the sails.
const TURN_SECONDS: f32 = 8.0;

/// Turns seen mills' sails.
pub(in crate::dungeon_map) struct TurningSailsPlugin;

impl Plugin for TurningSailsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            turn_sails
                .after(super::super::super::update_meshes::update_meshes)
                .run_if(in_state(GameView::Dungeon)),
        );
    }
}

/// The mesh of seen mills' sails in a layer (solid or see-through).
#[derive(Component)]
struct SailsPart(Layer);

#[allow(clippy::too_many_arguments)]
fn turn_sails(
    mut commands: Commands,
    shown: Res<Shown>,
    time: Res<Time>,
    preferences: Res<Preferences>,
    materials: Option<Res<SurfaceMaterials>>,
    scene: Query<Entity, With<DungeonScene>>,
    mut parts: Query<(&SailsPart, &Mesh3d, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if parts.is_empty() {
        let (Some(materials), Ok(scene)) = (materials, scene.single()) else {
            return;
        };
        let town = Surface::TownBlend.index();
        for (layer, material) in [
            (Layer::Solid, &materials.solid[town]),
            (Layer::SeeThrough, &materials.stairs_through[town]),
        ] {
            commands.entity(scene).with_child((
                SailsPart(layer),
                Mesh3d(meshes.add(Mesh::from(Cuboid::from_length(0.0)))),
                MeshMaterial3d(material.clone()),
                // Rebuilt every frame, so its bounds would go stale.
                NoFrustumCulling,
                NotShadowCaster,
                Visibility::Hidden,
            ));
        }
        return;
    }
    let still = preferences.graphics.reduce_motion;
    let turned = if still {
        0.0
    } else {
        time.elapsed_secs_wrapped() / TURN_SECONDS * TAU
    };
    for (part, mesh, mut visibility) in &mut parts {
        let mut builder = Builder::default();
        for sails in shown.mills.iter().filter(|s| s.layer == part.0) {
            // Mills apart by the golden angle, so none turn in step.
            let offset = f32::from(sails.id) * 2.4;
            draw_sails(&mut builder, sails, turned + offset);
        }
        let any = !builder.indices.is_empty();
        visibility.set_if_neq(if any {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if any && let Some(mut stored) = meshes.get_mut(&mesh.0) {
            *stored = builder.into_mesh();
        }
    }
}
