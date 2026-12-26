//! Creature animation (animation plan, `docs/context/design/looks-sound.md`): every model
//! walks by how far it moved, in a gait for its body plan, and stands with idle
//! motion; abilities begun are acted out over it (`action`). See
//! `docs/context/client/animation.md`.

mod abed;
#[cfg(feature = "debug-api")]
mod act_api;
mod action;
mod afloat;
mod apply;
mod busking;
#[cfg(feature = "debug-api")]
mod debug_api;
mod fall;
mod flight;
mod folded;
mod footfall;
mod gait;
#[cfg(feature = "debug-api")]
mod gesture_api;
mod idle;
mod off_screen;
mod pose;
mod posture;
mod slumber;
mod stride;
mod swan;
mod wobble;
mod wyrm;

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
                    action::take_breaths,
                    action::take_busy,
                    action::pick_up_at_once,
                    action::notice_flinches,
                    action::notice_shakes,
                    busking::mind_busking,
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

/// What a body is doing at the moment another module's test looks at it.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Moment {
    /// As its model is made, before it carries itself in any way.
    Rest,
    Standing,
    /// This far through its stride, 0 to 1.
    Walking(f32),
    /// On a chair, for those who can; others stand.
    Sitting,
    /// Its arms held out before it, raised this far from hanging in radians (half of pi
    /// straight ahead), as in a punch or a spell.
    Reaching(f32),
    /// Up in the air, this far through a beat of its wings, 0 to 1; those without stand.
    Flying(f32),
}

/// Where each joint of a rig is at a moment, as matrices over points at rest, for other
/// modules' tests.
#[cfg(test)]
pub(crate) fn joints_for_tests(rig: &crate::common::Rig, moment: Moment) -> Vec<Mat4> {
    let count = rig.joints.len();
    let body = gait::Body::of(rig);
    let mut walker = stride::Walker::new(0.0);
    let mut pose = pose::Pose::rest(count);
    match moment {
        Moment::Rest => {}
        // A snake lies in curves, and a long dragon stands in them.
        Moment::Standing => {
            if body.wave.is_some() || body.winds {
                pose = gait::walk(&body, count, &walker, &mut Vec::new());
            }
        }
        Moment::Walking(phase) => {
            walker.freeze(phase, apply::FROZEN_PACE);
            pose = gait::walk(&body, count, &walker, &mut Vec::new());
            folded::steady(&mut pose, rig);
        }
        Moment::Sitting => {
            if let Some(seated) = action::seated(&body, rig, count) {
                seated.over(&mut pose, rig, 1.0);
            }
        }
        Moment::Reaching(raised) => {
            for arm in &body.arms {
                pose.turn(arm.joints[0], action::limb::aim(arm.side, raised, 0.2));
            }
        }
        Moment::Flying(phase) => {
            let mut aloft = flight::Manner::of(rig).high;
            let beat = flight::Beat {
                seconds: 0.0,
                now: 0.0,
                seed: phase * std::f32::consts::TAU,
                still: false,
                free: 1.0,
            };
            let high = Some(shared::flight::Flight::High);
            flight::fly(&mut pose, rig, high, &mut aloft, beat);
        }
    }
    if let (Some(bones), false) = (wyrm::Bones::of(rig), moment == Moment::Rest) {
        walker.wyrm.going = walker.moving;
        wyrm::pose(&mut pose, &bones, &walker);
    }
    let free = f32::from(u8::from(moment != Moment::Sitting));
    if moment != Moment::Rest {
        posture::carry(&mut pose, &body, rig, free);
    }
    let mut placed: Vec<Mat4> = Vec::with_capacity(count);
    for (at, joint) in rig.joints.iter().enumerate() {
        let lift = joint.parent.map_or(pose.lift, |_| Vec3::ZERO);
        let local = Mat4::from_rotation_translation(pose.turns[at], rig.rest_local(at) + lift);
        placed.push(match joint.parent {
            Some(parent) => placed[parent] * local,
            None => local,
        });
    }
    (placed.into_iter().zip(rig.inverse_binds()))
        .map(|(joint, bind)| joint * bind)
        .collect()
}
