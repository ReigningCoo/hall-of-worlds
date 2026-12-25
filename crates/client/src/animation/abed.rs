//! Lying in bed on their back, and getting up (`common::Abed`): sitting up
//! first, then off the bed to where they stand beside it. Only bodies that can
//! sit on a chair lie so; any other just stands by its bed.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;
use shared::body::Role;
use shared::door::Side as Way;
use shared::furniture::Piece;

use super::action::limb::{aim, fold};
use super::gait::Body;
use super::pose::Pose;
use crate::common::rig::JointRole;
use crate::common::{Abed, BED_TOP_SHARE, Rig};
use crate::dungeon_map::CELL_SIZE;
use crate::view3d::MODEL_SCALE;

/// How much of getting up is sitting up; the rest is off the bed.
const SITTING_UP: f32 = 0.45;
/// How far the trunk's middle is over what the back lies on, as a share of the
/// legs' length.
const BACK_DEPTH: f32 = 0.13;
/// How far the top of the head is from the bed's head end, in cells.
const HEAD_GAP: f32 = 0.16;
/// How far to each side of a double bed's middle its sleepers lie, in cells.
const HALF_OF_DOUBLE: f32 = 0.4;

/// `pose` as it is in bed, for a model turned by `angle` whose owner stands in
/// cell `at`; `None` for a body that doesn't lie in one.
pub(super) fn abed(
    pose: &Pose,
    (rig, body): (&Rig, &Body),
    abed: &Abed,
    (angle, at): (f32, (i64, i64)),
) -> Option<Pose> {
    let legs = body.legs.iter().filter(|leg| leg.role == Role::Leg);
    if legs.count() != 2 || body.arms.is_empty() || body.upper_trunk.is_some() {
        return None;
    }
    let root = rig.joints.iter().position(|joint| joint.parent.is_none())?;
    let up = smooth((abed.risen / SITTING_UP).min(1.0));
    let off = smooth(((abed.risen - SITTING_UP) / (1.0 - SITTING_UP)).max(0.0));

    let mut bed = Pose::rest(rig.joints.len());
    let yaw = Quat::from_rotation_y(facing(abed.bed.facing) - angle);
    bed.turns[root] = yaw * Quat::from_rotation_x(-FRAC_PI_2 * (1.0 - up));
    for leg in &body.legs {
        // Flat on the bed, whatever the trunk does.
        bed.turns[leg.joints[0]] = aim(leg.side, FRAC_PI_2 * up, 0.06);
    }
    for arm in &body.arms {
        bed.turns[arm.joints[0]] = aim(arm.side, 0.1 + 0.2 * up, 0.15);
        if let Some(&elbow) = arm.joints.get(1) {
            bed.turns[elbow] = fold(0.25);
        }
    }
    for (at, joint) in rig.joints.iter().enumerate() {
        let tail = |at: usize| rig.joints[at].role == JointRole::Tail;
        if tail(at) && !joint.parent.is_some_and(tail) {
            // Laid between the legs, not down through the mattress.
            let way = (joint.to - joint.from).normalize_or(Vec3::NEG_Y);
            let along = Quat::from_rotation_arc(way, Vec3::NEG_Y);
            bed.turns[at] = along.slerp(Quat::IDENTITY, up);
        }
    }
    let pivot = rig.rest_local(root);
    let hips = hips(rig, body, pivot, &abed.bed, at);
    bed.lift = Quat::from_rotation_y(-angle) * hips - pivot;
    Some(bed.mixed(pose, off))
}

/// Where the trunk's lower end lies from the owner's place on the ground, in
/// the model's millimetres, east `+x` and south `+z`.
fn hips(rig: &Rig, body: &Body, pivot: Vec3, bed: &Piece, at: (i64, i64)) -> Vec3 {
    let cell = CELL_SIZE / MODEL_SCALE;
    let (wide, deep) = (f32::from(bed.size.0), f32::from(bed.size.1));
    let from_owner = |start: i64, own: i64| (start - own) as f32 - 0.5;
    let mut middle = Vec3::new(
        from_owner(bed.at.0, at.0) + wide / 2.0,
        0.0,
        from_owner(bed.at.1, at.1) + deep / 2.0,
    );
    let foot = Quat::from_rotation_y(facing(bed.facing)) * Vec3::Z;
    let across = foot.cross(Vec3::Y);
    if wide.min(deep) > 1.0 {
        // On the side they get up from.
        let nearer = if middle.dot(across) > 0.0 { -1.0 } else { 1.0 };
        middle += across * nearer * HALF_OF_DOUBLE;
    }
    let head = middle - foot * (wide.max(deep) / 2.0 - HEAD_GAP);
    let heads = |joint: &&crate::common::rig::RigJoint| joint.role == JointRole::Head;
    let top = (rig.joints.iter().filter(heads))
        .map(|joint| joint.from.y.max(joint.to.y))
        .fold(pivot.y, f32::max);
    let height = BED_TOP_SHARE * cell + BACK_DEPTH * body.reach;
    head * cell + foot * (top - pivot.y) + Vec3::Y * height
}

/// The turn about the vertical of a model lying with its feet this way: its
/// front, `+z`, is south.
fn facing(way: Way) -> f32 {
    match way {
        Way::South => 0.0,
        Way::East => FRAC_PI_2,
        Way::North => PI,
        Way::West => -FRAC_PI_2,
    }
}

/// Eased in and out.
fn smooth(share: f32) -> f32 {
    share * share * (3.0 - 2.0 * share)
}

#[cfg(test)]
mod tests;
