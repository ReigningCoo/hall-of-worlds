//! The shadow light: where the sun or brightest moon is, over what the camera
//! sees, giving no light itself.

use bevy::camera::visibility::RenderLayers;
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::super::daylight::{OutsideLight, open_air, open_to_sky};
use super::way::{Falling, capped};
use super::{SunShade, reach};
use crate::common::{
    CASTER_LAYER, CurrentDungeon, DrawnGround, Lightning, MapPosition, Preferences, Shadows,
};
use crate::player::Player;
use crate::view3d::{CAMERA_FOV_DEGREES, SHADOW_VIEW_LAYER, ViewCamera};

/// How much of the light coming straight from the sun or moon a shadow takes
/// away: the rest still comes from the sky all round.
const SHADE: f32 = 0.6;

/// How far off a surface its shadow is looked for, in the map's pixels: only
/// copies cast, never what the shadows fall on, so it needs next to nothing.
const NORMAL_BIAS: f32 = 0.5;

/// The one shadow light.
#[derive(Component)]
pub(super) struct ShadowLight;

/// Spawns it, off.
pub(super) fn spawn(mut commands: Commands) {
    commands.spawn((
        ShadowLight,
        DirectionalLight {
            illuminance: 0.0,
            shadow_maps_enabled: false,
            shadow_depth_bias: 0.0,
            shadow_normal_bias: NORMAL_BIAS,
            ..default()
        },
        Transform::default(),
        Visibility::Hidden,
        cascade((1.0, 2.0)),
        RenderLayers::from_layers(&[SHADOW_VIEW_LAYER, CASTER_LAYER]),
    ));
}

/// One cascade over this much of the view.
fn cascade((near, far): (f32, f32)) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: 1,
        minimum_distance: near,
        maximum_distance: far,
        ..default()
    }
    .build()
}

/// Turns it off, leaving the view.
pub(super) fn rest(
    light: Single<(&mut DirectionalLight, &mut Visibility), With<ShadowLight>>,
    mut shade: ResMut<SunShade>,
) {
    let (mut light, mut visibility) = light.into_inner();
    light.shadow_maps_enabled = false;
    *visibility = Visibility::Hidden;
    shade.set_if_neq(SunShade::default());
}

/// Every frame in this view: throws the shadows the light outside does, if
/// any of the level has the sky over it, eased from one hour to the next.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn follow_sun(
    (outside, lightning, time): (Res<OutsideLight>, Res<Lightning>, Res<Time>),
    (preferences, heights): (Res<Preferences>, Res<DrawnGround>),
    dungeon: Res<CurrentDungeon>,
    player: Single<&MapPosition, With<Player>>,
    camera: Single<&Transform, (With<ViewCamera>, Without<ShadowLight>)>,
    light: Single<
        (
            &mut DirectionalLight,
            &mut Transform,
            &mut Visibility,
            &mut CascadeShadowConfig,
        ),
        With<ShadowLight>,
    >,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    mut shade: ResMut<SunShade>,
    (mut falling, mut open): (Local<Falling>, Local<bool>),
) {
    let graphics = &preferences.graphics;
    let wanted = Falling {
        towards: capped(outside.towards),
        // Of the light as shown: Brightness lights a night more than its moon.
        taken: outside.light.max(Vec3::splat(graphics.least_light())) * outside.direct * SHADE,
    };
    if dungeon.is_changed() {
        *open = has_sky(&dungeon);
    }
    let casts = graphics.shadows != Shadows::Off && *open;
    // Shadows starting (arriving, the setting) are there at once.
    *falling = match graphics.reduce_motion || !casts {
        true => wanted,
        false => falling.eased(wanted, time.delta_secs()),
    };
    // Lightning lights everything from everywhere.
    let taken = match casts {
        true => falling.taken * (1.0 - lightning.0.clamp(0.0, 1.0)),
        false => Vec3::ZERO,
    };
    shade.set_if_neq(SunShade(taken));

    let on = taken != Vec3::ZERO;
    let (mut light, mut transform, mut visibility, mut config) = light.into_inner();
    if light.shadow_maps_enabled != on {
        light.shadow_maps_enabled = on;
    }
    visibility.set_if_neq(match on {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    });
    if !on {
        return;
    }
    let size = graphics.shadows.map_size();
    if shadow_map.size != size {
        shadow_map.size = size;
    }
    transform.set_if_neq(Transform::IDENTITY.looking_to(-falling.towards, Vec3::Y));
    let ground = heights.height_of(player.x, player.y) * CELL_SIZE;
    let (near, far) = reach::seen(&camera, CAMERA_FOV_DEGREES.to_radians(), ground);
    if config.minimum_distance != near || config.bounds != [far] {
        *config = cascade((near, far));
    }
}

/// Whether any of the level has the sky over it, for shadows to fall on.
fn has_sky(dungeon: &CurrentDungeon) -> bool {
    let (level, open_air) = (&dungeon.level, open_air(dungeon));
    let (min_x, min_y, width, height) = level.bounds();
    (min_y..min_y + height)
        .any(|y| (min_x..min_x + width).any(|x| open_to_sky(level.cell(x, y), open_air)))
}

#[cfg(test)]
mod tests;
