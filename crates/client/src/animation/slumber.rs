//! Asleep on its hoard (`common::Asleep`, dragons plan PR 4): down on its
//! belly with its legs folded beside it, its neck and tail curled round to one
//! side and its head on the ground, breathing slowly; and getting up again.

use bevy::prelude::*;
use shared::body::Role;

use super::folded::steady;
use super::gait::{Body, Chain};
use super::pose::Pose;
use crate::common::Rig;

/// How long lying down or getting up takes, in seconds.
const TAKES: f32 = 1.2;
/// How far it sinks onto its belly, as a share of its hips' height: a deep body,
/// and a long thin one.
const SINKS: f32 = 0.6;
const SINKS_THIN: f32 = 0.75;
/// How high over the ground its knees and ankles lie, of the bone above.
const KNEE: f32 = 0.35;
const ANKLE: f32 = 0.2;
/// How far its neck and tail curl round altogether, in radians.
const NECK_ROUND: f32 = 1.5;
const TAIL_ROUND: f32 = 2.3;
/// How far a long thin body's trunk does (`Rig::winds`), the same way.
const TRUNK_ROUND: f32 = 1.1;
/// How far its neck goes down at most from how it is held, in radians, tried a
/// step at a time, and how high its head's middle then lies, of its hips' height.
const NECK_DOWN: f32 = 1.4;
const NECK_STEPS: u16 = 28;
const HEAD_HIGH: f32 = 0.17;
/// Its breaths: radians a second, and how far they lift it, of its hips' height.
const BREATHS: f32 = 1.3;
const BREATH: f32 = 0.018;

/// Lays it over `pose` as far as `share` has come (0 up to 1 asleep), easing
/// that towards `asleep`.
pub(super) fn slumber(
    pose: &mut Pose,
    (rig, body): (&Rig, &Body),
    share: &mut f32,
    asleep: bool,
    (seconds, now, still): (f32, f32, bool),
) {
    let step = seconds / TAKES;
    *share = match asleep {
        true => (*share + step).min(1.0),
        false => (*share - step).max(0.0),
    };
    if *share <= 0.0 || body.legs.len() < 4 {
        return;
    }
    let mut lying = curled(rig, body);
    if !still {
        lying.lift.y += hips(rig, body) * BREATH * (now * BREATHS).sin();
    }
    let eased = *share * *share * (3.0 - 2.0 * *share);
    *pose = pose.mixed(&lying, eased);
}

/// Curled up asleep.
fn curled(rig: &Rig, body: &Body) -> Pose {
    let mut pose = Pose::rest(rig.joints.len());
    let sinks = if body.winds { SINKS_THIN } else { SINKS };
    let down = hips(rig, body) * sinks;
    pose.lift.y = -down;
    for leg in &body.legs {
        fold(&mut pose, rig, leg, down);
    }
    steady(&mut pose, rig);
    rest_head(&mut pose, rig, body, down);
    let coils = body.coils.len().max(1) as f32;
    for &coil in &body.coils {
        pose.turns[coil] = Quat::from_rotation_y(-TRUNK_ROUND / coils);
    }
    let bones = body.tail.len().max(1) as f32;
    for &tail in &body.tail {
        pose.turns[tail] = Quat::from_rotation_y(-TAIL_ROUND / bones);
    }
    pose
}

/// Brings the neck round and down until the head rests on the ground, level,
/// of a body come down by `down`.
fn rest_head(pose: &mut Pose, rig: &Rig, body: &Body, down: f32) {
    let ground = down + hips(rig, body) * HEAD_HIGH;
    let bones = body.necks.len().max(1) as f32;
    let round = Quat::from_rotation_y(NECK_ROUND / bones);
    // What each of its bones turns, brought down by `angle`, and where it ends.
    let brought = |angle: f32| {
        let turn = round * Quat::from_rotation_x(angle / bones);
        let start = (body.necks.first()).map_or(0.0, |&neck| rig.joints[neck].from.y);
        let mut turned = Quat::IDENTITY;
        let high = body.necks.iter().fold(start, |high, &neck| {
            turned *= turn;
            high + (turned * (rig.joints[neck].to - rig.joints[neck].from)).y
        });
        (turn, turned, high)
    };
    let angles = (0..=NECK_STEPS).map(|n| NECK_DOWN * f32::from(n) / f32::from(NECK_STEPS));
    let mut lowest = brought(0.0);
    for tried in angles.map(brought).take_while(|&(.., high)| high >= ground) {
        lowest = tried;
    }
    let (turn, turned, _) = lowest;
    for &neck in &body.necks {
        pose.turns[neck] = turn;
    }
    for &head in &body.heads {
        let bone = rig.joints[head].to - rig.joints[head].from;
        let level = Quat::from_rotation_y(NECK_ROUND)
            * Quat::from_rotation_arc(bone.normalize_or(Vec3::Z), Vec3::Z);
        pose.turns[head] = turned.inverse() * level;
    }
}

/// How high its hips and shoulders are on average (`Body::reach` is sideways,
/// for legs held out).
fn hips(rig: &Rig, body: &Body) -> f32 {
    let high = body.legs.iter().filter_map(|leg| leg.joints.first());
    high.map(|&hip| rig.joints[hip].from.y).sum::<f32>() / body.legs.len().max(1) as f32
}

/// Folds a leg up beside a body come down by `down`: a foreleg's elbow back
/// and a hind leg's knee forwards, just off the ground, the next bone back
/// along the ground the other way, and the foot flat, forwards.
fn fold(pose: &mut Pose, rig: &Rig, leg: &Chain, down: f32) {
    let ahead = if leg.role == Role::Hindleg { 1.0 } else { -1.0 };
    let side = leg.side.sign() as f32;
    let ground = (leg.joints.last()).map_or(0.0, |&foot| rig.joints[foot].to.y) + down;
    // What the bones before have turned, and where the last one ends.
    let mut turned = Quat::IDENTITY;
    let mut end = leg
        .joints
        .first()
        .map_or(Vec3::ZERO, |&hip| rig.joints[hip].from);
    for (nth, &at) in leg.joints.iter().enumerate() {
        let bone = rig.joints[at].to - rig.joints[at].from;
        let length = bone.length();
        let (way, height) = match nth {
            0 => (Vec3::new(0.35 * side, 0.0, ahead), KNEE * length),
            1 => (Vec3::new(0.1 * side, 0.0, -ahead), ANKLE * length),
            _ => (Vec3::Z, 0.0),
        };
        // As far down as `height` over the ground, and the rest along it.
        let drop = (ground + height - end.y).clamp(-length, length);
        let along = (length * length - drop * drop).max(0.0).sqrt();
        let to = way.normalize() * along + Vec3::Y * drop;
        let whole = Quat::from_rotation_arc(bone.normalize_or(Vec3::Z), to.normalize_or(Vec3::Z));
        pose.turns[at] = turned.inverse() * whole;
        (turned, end) = (whole, end + to);
    }
}

#[cfg(test)]
mod tests;
