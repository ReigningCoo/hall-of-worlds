//! Shadows from the sun or the brightest moon in sites and the wilderness
//! (shadows plan PR 2, `docs/context/shadows.md`): purely visual, and only as
//! Graphics › Shadows allows.
//!
//! Sites' surfaces are lit by radiance, not by Bevy's lights, so the one
//! directional light here gives no light: it only draws a shadow map, from
//! copies of what casts (`casters`) that the camera doesn't draw. Surfaces
//! under the sky take `SunShade` away from their light where the map says
//! shaded (`assets/shaders/sun_shade.wesl`). It is off with nothing casting
//! (underground, the Hall of Worlds).

use bevy::prelude::*;

use super::update_meshes;
use crate::common::GameView;
use crate::view3d::View3dSystems;

mod casters;
mod light;
mod reach;
mod standing;
mod way;

pub(super) use casters::CasterMaterial;

/// What the shadow takes from the light of whatever it falls on now, linear
/// RGB; nothing while there are no shadows.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct SunShade(pub(super) Vec3);

/// The shadow light and what surfaces are told of it.
pub(super) struct SunShadowsPlugin;

impl Plugin for SunShadowsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SunShade>()
            .init_resource::<CasterMaterial>()
            .add_systems(Startup, light::spawn)
            .add_systems(OnExit(GameView::Dungeon), light::rest)
            .add_systems(
                Update,
                (
                    light::follow_sun.after(View3dSystems::Place),
                    standing::stand_casters.after(update_meshes),
                )
                    .run_if(in_state(GameView::Dungeon)),
            );
    }
}
