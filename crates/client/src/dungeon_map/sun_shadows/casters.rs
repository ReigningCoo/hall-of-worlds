//! What throws shadows: copies of models on a layer of their own, seen by the
//! shadow light and not by the camera, so shadows stay whole wherever the
//! models themselves are cut at the edge of sight, and never sway.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

/// The layer the copies are on.
pub(super) const CASTER_LAYER: usize = 3;

/// On each copy.
#[derive(Component)]
pub(in crate::dungeon_map) struct SunCaster;

/// The one plain material every copy is drawn into the shadow map with.
#[derive(Resource)]
pub(in crate::dungeon_map) struct CasterMaterial(Handle<StandardMaterial>);

impl FromWorld for CasterMaterial {
    fn from_world(world: &mut World) -> Self {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        Self(materials.add(StandardMaterial {
            unlit: true,
            // Leaves are single sheets: both sides stop the light.
            cull_mode: None,
            ..default()
        }))
    }
}

impl CasterMaterial {
    /// A copy of `mesh` throwing its shadow, to spawn as a child of what is
    /// drawn with it.
    pub(in crate::dungeon_map) fn casting(&self, mesh: &Handle<Mesh>) -> impl Bundle + use<> {
        (
            SunCaster,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(self.0.clone()),
            RenderLayers::layer(CASTER_LAYER),
        )
    }
}
