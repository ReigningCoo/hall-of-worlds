//! The world map point under a place in the window: the ray from the camera
//! through it followed down to the terrain, for clicks and the menu of
//! choices alike.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::rivers::KnownRivers;
use super::terrain::HeightCache;
use super::view_square;
use crate::common::{CurrentWorld, GameClock, MapPosition, Preferences};
use crate::player::Player;
use crate::surface_style::SurfaceStyle;
use crate::view3d::{OrbitCamera, ViewCamera};

/// What finding the terrain under the pointer needs.
#[derive(SystemParam)]
pub(super) struct PointUnder<'w, 's> {
    camera: Single<
        'w,
        's,
        (
            &'static Camera,
            &'static GlobalTransform,
            &'static OrbitCamera,
        ),
        With<ViewCamera>,
    >,
    player: Single<'w, 's, &'static MapPosition, With<Player>>,
    world: Res<'w, CurrentWorld>,
    clock: Res<'w, GameClock>,
    style: Res<'w, SurfaceStyle>,
    known_rivers: Res<'w, KnownRivers>,
    cache: Option<ResMut<'w, HeightCache>>,
    preferences: Res<'w, Preferences>,
}

impl PointUnder<'_, '_> {
    /// The world map point the terrain shows at `at` (window pixels), if the
    /// ray meets its top.
    pub(super) fn point(&mut self, at: Vec2) -> Option<(i64, i64)> {
        let (camera, camera_transform, orbit) = *self.camera;
        let ray = camera.viewport_to_world(camera_transform, at).ok()?;
        let cache = self.cache.as_mut()?;
        let world = &self.world;
        let water_level = world.water_level(&self.clock);
        let (style, rivers) = (&*self.style, &*self.known_rivers);
        super::picking::pick(
            ray,
            (self.player.x, self.player.y),
            view_square(orbit, self.preferences.graphics.view_distance),
            cache,
            &world.surface,
            style,
            water_level,
            |cache: &mut HeightCache, x: i64, z: i64| {
                super::terrain::canopy_lift(
                    cache,
                    &world.surface,
                    &world.climate,
                    &world.vegetation,
                    rivers,
                    style,
                    water_level,
                    (x, z),
                )
            },
        )
    }
}
