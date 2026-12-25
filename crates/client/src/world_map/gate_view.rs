//! How a World Gate's token stands on the world map: turned to face the
//! camera whichever way the view is turned, with a white light at its apex
//! that makes it stand out at night, its glow as wide as a town's.

use bevy::prelude::*;

use shared::poi::PoiKind;

use super::poi_model::BASE_RADIUS;
use super::town_light;
use crate::hall_view::BrokenLooks;
use crate::view3d::{OrbitCamera, ViewCamera};

/// How far a gate's glow reaches on the ground: as far as a town's (owner,
/// 2026-12-09), in grid points.
fn light_reach() -> f32 {
    let town = town_light::reach_by_base(PoiKind::Town).expect("towns have a light");
    BASE_RADIUS * town
}

/// On the part of a gate's token (its base, model, outline, water and light)
/// that turns to face the camera.
#[derive(Component)]
pub(super) struct GateTurn;

/// The least of its light a broken gate gives.
const DARK_LIGHT: f32 = 0.2;

/// On a gate's light: which Hall gate it leads to (`GatePlace::number`), and
/// its lumens while whole.
#[derive(Component)]
pub(super) struct GateGlow {
    place: u32,
    whole: f32,
}

/// Dims the light of a broken gate, as far as it is broken.
pub(super) fn dim_broken(
    time: Res<Time>,
    looks: Res<BrokenLooks>,
    mut lights: Query<(&GateGlow, &mut PointLight)>,
) {
    for (glow, mut light) in &mut lights {
        let share = DARK_LIGHT + (1.0 - DARK_LIGHT) * looks.light(glow.place, &time);
        let wanted = glow.whole * share;
        if light.intensity != wanted {
            light.intensity = wanted;
        }
    }
}

/// Spawns the turning part of a gate's token as a child of its view, with
/// the light `apex` above the view's centre (`place`'s, a
/// `GatePlace::number`), and returns it for the rest to
/// be put on.
pub(super) fn spawn_turn(commands: &mut Commands, view: Entity, apex: f32, place: u32) -> Entity {
    let (intensity, range) = town_light::glow(light_reach(), apex);
    let turn = commands
        .spawn((GateTurn, Transform::default(), Visibility::Inherited))
        .with_child((
            GateGlow {
                place,
                whole: intensity,
            },
            PointLight {
                color: Color::WHITE,
                intensity,
                range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, apex, 0.0),
        ))
        .id();
    commands.entity(view).add_child(turn);
    turn
}

/// Every frame, after tokens are placed: turns each gate as far as the camera
/// is turned, so its front always faces the screen.
pub(super) fn face_camera(
    camera: Single<&OrbitCamera, With<ViewCamera>>,
    mut gates: Query<&mut Transform, With<GateTurn>>,
) {
    let rotation = Quat::from_rotation_y(camera.yaw);
    for mut transform in &mut gates {
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
    }
}
