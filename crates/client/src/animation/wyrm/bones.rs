//! A wyrm's bones in a row: its trunk and tail from the front back, then its neck and head.

use bevy::prelude::*;

use crate::common::Rig;
use crate::common::rig::JointRole;

/// One bone: its joint and how long it is, in millimetres.
#[derive(Clone, Copy, Debug)]
pub(in crate::animation) struct Bone {
    pub joint: usize,
    pub long: f32,
}

#[derive(Clone, Debug)]
pub(in crate::animation) struct Bones {
    /// The forebody (the root, which turns about its back end) first, each next hanging
    /// from the back end of the one in front.
    pub row: Vec<Bone>,
    pub neck: Bone,
    pub head: Bone,
    /// How far up the neck goes at rest, in radians.
    pub neck_rises: f32,
    /// Where the forebody's back end is at rest.
    pub root: Vec3,
}

impl Bones {
    /// `None` for anything but a wyrm (`Rig::wyrm`).
    pub fn of(rig: &Rig) -> Option<Self> {
        let bone = |joint: usize| Bone {
            joint,
            long: rig.joints[joint].from.distance(rig.joints[joint].to),
        };
        let all = |role: JointRole| {
            let joints = rig.joints.iter().enumerate();
            joints.filter_map(move |(at, joint)| (joint.role == role).then_some(at))
        };
        let neck = all(JointRole::Neck).next().filter(|_| rig.wyrm)?;
        let head = all(JointRole::Head).next()?;
        let up = rig.joints[neck].to - rig.joints[neck].from;
        let row = all(JointRole::Trunk).chain(all(JointRole::Tail));
        Some(Bones {
            row: row.map(bone).collect(),
            neck: bone(neck),
            head: bone(head),
            neck_rises: up.y.atan2(up.z),
            root: rig.joints[0].from,
        })
    }

    /// How long its trunk and tail are together.
    pub fn long(&self) -> f32 {
        self.row.iter().map(|bone| bone.long).sum()
    }
}
