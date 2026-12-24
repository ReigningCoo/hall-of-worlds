//! A mute swan's own poses: sitting in the water it swims on, its wings raised and
//! arched over its back (`busking`), and beaten as it lunges at whoever it strikes with
//! them.

mod lunge;
mod raised;

use std::f32::consts::TAU;

use shared::ability::Ability;
use shared::combat::Natural;
use shared::creature::CreatureKind;

use super::action::moment;
use super::flight::wings;
use super::pose::Pose;
use super::stride::Walker;
use crate::common::{Acting, Rig};
use crate::dungeon_map::SURFACE_DROP;
use crate::view3d::MODEL_SCALE;
use lunge::lunge;
use raised::raise;

/// How far its spine at the hips is over the water, in millimetres: a swan sits deep.
const AFLOAT: f32 = -30.0;
/// Seconds to settle on the water or stand up out of it, and to raise its wings.
const SETTLE_SECONDS: f32 = 0.35;
const RAISE_SECONDS: f32 = 0.7;
/// Wing beats a second as it strikes.
const BEATS: f32 = 5.0;

/// What a swan is about this frame.
#[derive(Clone, Copy)]
pub(super) struct Swan {
    pub on_water: bool,
    pub busking: bool,
    /// How far into a blow with its wings it is, 0 if none.
    pub striking: f32,
    pub seconds: f32,
    pub now: f32,
}

/// How far into a blow struck with its wings a swan acting this is, 0 if none; held at
/// a moment (`Frozen::act`).
pub(super) fn wing_beating(acting: Option<&Acting>, held: Option<f32>, now: f32) -> f32 {
    acting
        .filter(|acting| acting.ability == Ability::Attack)
        .filter(|acting| {
            let nth = u64::from(acting.nth);
            CreatureKind::MuteSwan.natural_attack(nth) == Natural::Wings
        })
        .and_then(|acting| moment(acting, held.map_or(now, |at| acting.started + at)))
        .map_or(0.0, |moment| moment.weight)
}

fn eased(from: f32, on: bool, step: f32) -> f32 {
    let to = f32::from(u8::from(on));
    from + (to - from).clamp(-step, step)
}

fn smooth(share: f32) -> f32 {
    share * share * (3.0 - 2.0 * share)
}

pub(super) fn swan(pose: &mut Pose, rig: &Rig, walker: &mut Walker, on: Swan) {
    walker.afloat = eased(walker.afloat, on.on_water, on.seconds / SETTLE_SECONDS);
    walker.raised = eased(walker.raised, on.busking, on.seconds / RAISE_SECONDS);
    let water = -SURFACE_DROP / MODEL_SCALE + AFLOAT;
    let down = water - rig.joints[0].from.y;
    pose.lift.y += down * smooth(walker.afloat);
    raise(pose, rig, smooth(walker.raised) * (1.0 - on.striking));
    if on.striking > 0.0 {
        wings::open(pose, rig, on.striking * 0.85, on.now * BEATS * TAU);
        lunge(pose, rig, on.striking);
    }
}

#[cfg(test)]
mod tests;
