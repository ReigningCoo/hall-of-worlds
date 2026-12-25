//! The 3D view shared by the world map and the dungeon view: the orbiting
//! camera and the entity tokens. See `docs/context/client/view3d.md`.
//!
//! The current view (`common::GameView`) draws its own scene and sets
//! `ViewGrid`, which says how big a grid cell is and where the floor is; this
//! module keeps the camera on the player and the tokens on their owners.

mod anti_aliasing;
mod bands;
mod camera;
mod clearance;
mod grid;
mod light_clusters;
mod place;
mod render_scale;
mod ring_ground;
mod scene_shown;
mod token;

use bevy::pbr::{ScreenSpaceTransmission, ScreenSpaceTransmissionQuality};
use bevy::prelude::*;
use bevy::render::view::{DebandDither, Tonemapping};

use crate::common::GameView;
use crate::player::PlayerSystems;
pub use camera::OrbitCamera;
pub use grid::ViewGrid;
use place::{ViewRoll, place_camera_and_tokens};
pub use ring_ground::{RingCorner, RingGround};
pub use scene_shown::SHADOW_VIEW_LAYER;
use token::TokenAssets;
pub use token::{
    AFTER_XRAYS, Aloft, ClickedToken, DIAMETER as TOKEN_DIAMETER, HoveredToken, MODEL_SCALE,
    ModelAnchor, ModelJoint, TURN_SPEED as MODEL_TURN_SPEED, TokenFlash, TokenView, XRAY_WHITE,
    XrayMaterial,
};

/// Vertical field of view. Narrow (a "long lens" from far away) flattens the
/// perspective, so the map's sides stay closer to vertical.
pub const CAMERA_FOV_DEGREES: f32 = 20.0;

/// Starting camera distance from the point it looks at; with the narrow field
/// of view this frames the world map's whole 400×400 window.
pub const CAMERA_DISTANCE: f32 = 1100.0;

/// How far the camera draws: well beyond the default range, as it is far
/// away (in the Hall of Worlds it looks 70 tiles along, further out). Its
/// light slices end here too (`light_clusters`).
const DRAW_DISTANCE: f32 = CAMERA_DISTANCE * 3.0;

/// Starting camera angle above the horizon.
pub const CAMERA_PITCH_DEGREES: f32 = 34.0;

/// In the starting view, the camera looks this far from the player towards
/// itself (south at first), so the near edge and its face fit on screen.
const LOOK_AHEAD: f32 = 40.0;

pub struct View3dPlugin;

impl Plugin for View3dPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<XrayMaterial>::default())
            .add_plugins(MaterialPlugin::<token::HullMaterial>::default())
            .add_plugins(MaterialPlugin::<crate::common::ModelMaterial>::default())
            .add_plugins(MaterialPlugin::<token::FlashMaterial>::default())
            .add_plugins(MaterialPlugin::<token::VoidMaterial>::default())
            .init_resource::<token::FlashMaterials>()
            .init_resource::<token::VoidMaterials>()
            .init_resource::<crate::common::CasterMaterial>()
            .init_resource::<token::HullMaterials>()
            .init_resource::<ViewGrid>()
            .init_resource::<ViewRoll>()
            .init_resource::<RingGround>()
            .init_resource::<ClickedToken>()
            .init_resource::<HoveredToken>()
            .configure_sets(Update, View3dSystems::Click.in_set(PlayerSystems::Input))
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (
                    (
                        camera::control_with_mouse,
                        camera::control_with_touch,
                        camera::control_with_keys,
                    )
                        .in_set(PlayerSystems::Input),
                    token::find_token_under_cursor.in_set(View3dSystems::Click),
                    anti_aliasing::apply_anti_aliasing,
                    render_scale::apply_render_scale,
                    scene_shown::show_scene_when_welcomed,
                ),
            )
            .add_systems(
                Update,
                (
                    token::grow_hulls,
                    token::sync_tokens,
                    token::sync_icons,
                    token::sync_models,
                    token::flash_models,
                    token::flash_tokens,
                    place_camera_and_tokens,
                    // The world map finds its own (`world_map::tokens`).
                    ring_ground::find_ring_ground.run_if(in_state(GameView::Dungeon)),
                    token::turn_models,
                    token::fade_models,
                    bands::drift_bands,
                )
                    .chain()
                    .in_set(View3dSystems::Place)
                    .after(PlayerSystems::Travel),
            );
        #[cfg(feature = "debug-api")]
        token::add_flash_debug_api(app);
        #[cfg(feature = "debug-api")]
        token::add_pose_debug_api(app);
    }
}

/// `Click` (part of `PlayerSystems::Input`) finds the clicked token
/// (`ClickedToken`); systems handling clicks run after it. `Place` puts the
/// camera and tokens in position each frame. A view that adjusts token
/// heights (the world map rests them on the terrain) runs
/// `.after(View3dSystems::Place)`.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub enum View3dSystems {
    Click,
    Place,
}

/// Marks the one camera every 3D view draws through.
#[derive(Component)]
pub struct ViewCamera;

fn spawn_camera(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    // Starts at the origin; `place_camera_and_tokens` moves it to the player.
    let orbit = OrbitCamera::new(
        CAMERA_PITCH_DEGREES.to_radians(),
        CAMERA_DISTANCE,
        LOOK_AHEAD,
    );
    commands.spawn((
        ViewCamera,
        orbit,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: CAMERA_FOV_DEGREES.to_radians(),
            far: DRAW_DISTANCE,
            ..default()
        }),
        light_clusters::light_clusters(DRAW_DISTANCE),
        orbit.transform(Vec3::ZERO),
        // The default tonemapping desaturates colours (pastel); show the
        // colours as authored instead.
        Tonemapping::None,
        // Dithering only works with tonemapping.
        DebandDither::Disabled,
        // Heat haze over lava reads a copy of the screen (`dungeon_map`'s
        // `liquid/haze.rs`), made only while something transmissive is drawn.
        ScreenSpaceTransmission {
            steps: 1,
            quality: ScreenSpaceTransmissionQuality::Low,
        },
        // Nothing of the scene until welcomed (`scene_shown`).
        scene_shown::layers_for(false),
    ));

    commands.insert_resource(TokenAssets::new(&mut meshes));
}
