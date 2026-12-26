//! A snake's trunk in the rig (Bestiary plan PR 13): a body lying along the
//! ground (`Parts::slither`) bends all along it, so its trunk is a chain of
//! bones from the neck back to the tail rather than one: the first (the
//! root, `trunk`) the forebody, each next (`trunk.1` on) hanging from the one
//! in front, so a wave sent down them (`animation`'s slither) leaves the head
//! on its way.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::body::is_wyrm;
use super::bones::BodyPart;
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint};

/// How many bones a fish's trunk bends at, and a snake's.
const FISH: usize = 6;
const SNAKE: usize = 12;
/// A wyrm's, so thick that few would pinch it.
const WYRM: usize = 16;
/// And a long body's on legs (`Parts::winds`).
const WINDING: usize = 7;

/// A snake's trunk bones, from `neck` (where the neck starts) back along its
/// spine: the first's and the last's joints.
pub(super) fn coils(
    rig: &mut Rig,
    layout: &Layout,
    neck: Vec3,
    on: Option<usize>,
) -> (usize, usize) {
    let spine = &layout.spine;
    let length = spine.neck_base;
    let segments = match (layout.parts.fins, layout.parts.winds) {
        (true, _) => FISH,
        (_, true) => WINDING,
        _ if is_wyrm(layout) => WYRM,
        _ => SNAKE,
    };
    let at = |k: usize| match k {
        0 => neck,
        k => {
            let along = length * (segments - k) as i32 / segments as i32;
            let [x, y, z] = spine.at(along);
            Vec3::new(x as f32, y as f32, z as f32)
        }
    };
    let mut parent = on;
    let mut first = None;
    for bone in 0..segments {
        // The root turns about its rear end (as a beast's trunk does), the
        // rest about where they meet the bone in front.
        let (from, to) = match bone {
            0 => (at(1), at(0)),
            k => (at(k), at(k + 1)),
        };
        rig.joints.push(RigJoint {
            part: BodyPart::TRUNK,
            parent,
            from,
            to,
            role: JointRole::Trunk,
            side: None,
            bone,
            nth: 0,
            upper: false,
        });
        let joint = rig.joints.len() - 1;
        first.get_or_insert(joint);
        parent = Some(joint);
    }
    (first.unwrap_or(0), parent.unwrap_or(0))
}
