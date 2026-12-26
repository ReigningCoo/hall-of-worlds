//! Walking, for any body plan, read from the rig's roles (`Body`): legs by their
//! kind (`legs`), arms against them (`arms`), and the head and tail (`head`). A
//! taur walks on four and swings its arms as a person; wings stay folded. A
//! snake slithers (`slither`), a fish swims (`swim`), a long dragon winds (`winding`).

mod arms;
pub(super) mod body;
pub(super) mod crouch;
mod head;
mod legs;
pub(super) mod settle;
mod slither;
mod sneak;
pub(super) mod step;
mod swim;
mod winding;

use super::pose::Pose;
use super::stride::Walker;
pub(super) use body::{Body, Chain};
pub(super) use slither::lie;
pub(super) use sneak::sneak;

/// The walking pose for a body at its walker's place in its stride (or settling).
/// The legs are never eased (a planted foot would slide); the arms, head and tail
/// come in and go by `Walker::moving`. Each leg's sine and lift go into `legs`,
/// for settling when it stops (`Walker::legs`).
pub(super) fn walk(
    body: &Body,
    joints: usize,
    walker: &Walker,
    legs: &mut Vec<(f32, f32)>,
) -> Pose {
    let mut pose = Pose::rest(joints);
    if body.swims {
        swim::swim(&mut pose, body, walker);
        return pose;
    }
    if body.slither {
        slither::slither(&mut pose, body, walker);
        return pose;
    }
    let angles = legs::step_legs(&mut pose, body, walker, legs);
    let swing = walker.moving * (1.0 - (1.0 - sneak::ARM_SWING) * walker.sneak);
    arms::swing_arms(&mut pose, body, &angles, swing);
    if body.winds {
        winding::wind(&mut pose, body, walker);
    }
    let mut upper = Pose::rest(joints);
    head::head_and_tail(&mut upper, body, walker);
    pose.and(&Pose::rest(joints).mixed(&upper, walker.moving))
}
