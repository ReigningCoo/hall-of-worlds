//! The one sphere of stars: kept on the camera's position (never turned with
//! it) and shown only behind the Hall and The Way Inn.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::protocol::LevelKind;

use super::material::StarfieldMaterial;
use crate::common::{CurrentDungeon, GameView};
use crate::view3d::ViewCamera;

/// The sphere's radius: any size will do, as the shader puts it at the far
/// plane; small, well inside the camera's far plane and outside its near one.
const RADIUS: f32 = 10.0;

/// Marks the starfield's sphere.
#[derive(Component)]
pub(super) struct Sky;

pub(super) fn spawn_sky(
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StarfieldMaterial>>,
    mut commands: Commands,
) {
    commands.spawn((
        Sky,
        Mesh3d(meshes.add(Sphere::new(RADIUS).mesh().uv(32, 16))),
        MeshMaterial3d(materials.add(StarfieldMaterial::default())),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

/// Puts the sphere's middle on the camera, by translation only: the stars
/// are at infinity.
pub(super) fn follow_camera(
    camera: Single<&Transform, (With<ViewCamera>, Without<Sky>)>,
    mut sky: Single<&mut Transform, With<Sky>>,
) {
    sky.translation = camera.translation;
}

/// Shows the stars only in the dungeon view on the Hall or in the inn.
pub(super) fn show_sky(
    view: Res<State<GameView>>,
    dungeon: Res<CurrentDungeon>,
    mut sky: Single<&mut Visibility, With<Sky>>,
) {
    let shown = *view.get() == GameView::Dungeon
        && dungeon
            .info
            .as_ref()
            .is_some_and(|info| shows_stars(info.kind));
    sky.set_if_neq(if shown {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
}

/// Whether a level has the void (and so the stars) round it.
pub(super) fn shows_stars(kind: LevelKind) -> bool {
    matches!(kind, LevelKind::Hall { .. } | LevelKind::Inn)
}
