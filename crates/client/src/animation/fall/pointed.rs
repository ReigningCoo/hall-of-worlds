//! Turning a rig's bones to point ways told as the whole body stands.

use bevy::prelude::*;

use crate::animation::pose::Pose;
use crate::common::Rig;
use crate::common::rig::RigJoint;

/// Turns each bone `share` of the way from how it rests to the `way` told for it
/// (told by its place in the rig too); the rest go with the bones they hang from. The
/// root's turn is left alone, as it turns everything.
pub(super) fn point_bones(
    pose: &mut Pose,
    rig: &Rig,
    share: f32,
    way: impl Fn(usize, &RigJoint) -> Option<Vec3>,
) {
    // Each joint's own turn is what is left of its bone's after the one before's.
    let mut whole = vec![Quat::IDENTITY; rig.joints.len()];
    for (at, joint) in rig.joints.iter().enumerate() {
        let Some(parent) = joint.parent else {
            continue;
        };
        let before = whole[parent];
        whole[at] = match way(at, joint) {
            Some(way) => {
                let rest = (joint.to - joint.from).normalize_or(way);
                Quat::IDENTITY.slerp(Quat::from_rotation_arc(rest, way), share)
            }
            None => before,
        };
        pose.turn(at, before.inverse() * whole[at]);
    }
}
