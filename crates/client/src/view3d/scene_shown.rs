//! The 3D scene is drawn only once the server has welcomed the player. Until then
//! the loading screen and the startup menu cover it, but drawing it anyway made
//! the graphics card's programs for it (models, outlines) in the first frames,
//! which in a browser hold up the page while each one is compiled.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use super::ViewCamera;
use crate::common::{GameView, ServerStatus};

/// A layer nothing is on: the view camera looks at it while the scene is hidden,
/// so it still draws the interface but no models.
const NOTHING_LAYER: usize = 31;

/// A layer nothing is drawn on, which the view camera is on as well as the
/// scene's. Bevy gives a view only the lights sharing a layer with it, so a
/// light on this one and on its casters' own layer throws shadows the camera
/// sees from things it doesn't draw, and from nothing else (`dungeon_map`'s
/// `sun_shadows`).
pub const SHADOW_VIEW_LAYER: usize = 2;

/// The layers the view camera draws: the scene's (Bevy's default, 0) once
/// welcomed, otherwise none of the models.
pub(super) fn layers_for(welcomed: bool) -> RenderLayers {
    match welcomed {
        true => RenderLayers::default().with(SHADOW_VIEW_LAYER),
        false => RenderLayers::layer(NOTHING_LAYER),
    }
}

/// Starts or stops drawing the scene as the welcome comes or goes. The loading
/// screen stays up for a few frames after the welcome, so the programs are made
/// behind it.
pub(super) fn show_scene_when_welcomed(
    status: Res<ServerStatus>,
    view: Res<State<GameView>>,
    mut camera: Single<&mut RenderLayers, With<ViewCamera>>,
) {
    let welcomed = status.is_connected() && *view.get() != GameView::Connecting;
    let layers = layers_for(welcomed);
    if **camera != layers {
        **camera = layers;
    }
}
