//! Creature animation (animation plan PR 2, `docs/context/animation.md`): every
//! model walks by how far it moved, in a gait for its body plan, and stands with
//! idle motion. See `docs/context/client/animation.md`.

mod apply;
#[cfg(feature = "debug-api")]
mod debug_api;
mod gait;
mod idle;
mod pose;
mod stride;

use bevy::prelude::*;

use crate::view3d::View3dSystems;

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Frozen>()
            .add_systems(Update, apply::animate.after(View3dSystems::Place));
        #[cfg(feature = "debug-api")]
        debug_api::add(app);
    }
}

/// The debug API's hold on animation (`client.stride`): every walk at one phase and
/// pace, or no joints written at all.
#[derive(Resource, Default)]
struct Frozen {
    phase: Option<f32>,
    pace: Option<f32>,
    off: bool,
}
