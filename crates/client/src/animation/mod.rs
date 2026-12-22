//! Creature animation (animation plan, `docs/context/animation.md`): every model
//! walks by how far it moved, in a gait for its body plan, and stands with idle
//! motion; abilities begun are acted out over it (`action`). See
//! `docs/context/client/animation.md`.

#[cfg(feature = "debug-api")]
mod act_api;
mod action;
mod apply;
#[cfg(feature = "debug-api")]
mod debug_api;
mod fall;
mod flight;
mod footfall;
mod gait;
#[cfg(feature = "debug-api")]
mod gesture_api;
mod idle;
mod pose;
mod stride;
mod wobble;

use bevy::prelude::*;

use crate::view3d::View3dSystems;

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Frozen>()
            .add_message::<crate::common::Footfall>()
            .add_systems(
                Update,
                (
                    action::take_acting,
                    action::take_casts,
                    action::take_busy,
                    action::pick_up_at_once,
                    action::notice_flinches,
                    action::notice_shakes,
                )
                    .before(apply::animate)
                    .after(View3dSystems::Place),
            )
            .add_systems(
                Update,
                (apply::animate, fall::collapse).after(View3dSystems::Place),
            );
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
    /// Every model held crouched to sneak, or standing (`client.stride`'s `sneak`).
    sneak: Option<bool>,
    /// Every action held this many seconds after it began (`client.act`).
    act: Option<f32>,
}
