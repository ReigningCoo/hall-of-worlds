//! Walking, for any body plan, read from the rig's roles (`Body`): legs by their
//! kind (`legs`), arms against them (`arms`), and the head and tail (`head`). A
//! taur walks on four and swings its arms as a person; wings stay folded.

mod arms;
pub(super) mod body;
mod head;
mod legs;
pub(super) mod step;

use super::pose::Pose;
use super::stride::Walker;
pub(super) use body::Body;

/// The walking pose for a body at its walker's place in its stride, at full stride;
/// `Pose::mixed` from rest by `Walker::moving` eases it in and out.
pub(super) fn walk(body: &Body, joints: usize, walker: &Walker) -> Pose {
    let mut pose = Pose::rest(joints);
    let angles = legs::step_legs(&mut pose, body, walker);
    arms::swing_arms(&mut pose, body, &angles);
    head::head_and_tail(&mut pose, body, walker);
    pose
}
