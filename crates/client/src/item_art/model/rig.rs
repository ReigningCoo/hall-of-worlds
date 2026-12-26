//! A body's skeleton for skinning (`common::Rig`): the trunk, neck, head, each
//! limb's bones, folded wings and a tail, each joint hanging from the one before it, and a taur's
//! upper body standing on its lower one; a snake's trunk, or a long dragon's, a chain (`coils`).

use bevy::prelude::*;
use shared::body::{Feet, Layout, Role};

use super::super::body::{HeadAxes, Kind, arthropods, neck_root, tail_path, wing_joints};
use super::bones::BodyPart;
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint};

fn point(mm: [i32; 3]) -> Vec3 {
    Vec3::new(mm[0] as f32, mm[1] as f32, mm[2] as f32)
}

/// The rig of this body, and of a taur's upper body on its trunk.
pub(in crate::item_art) fn rig_of(layout: &Layout) -> Rig {
    let mut rig = Rig::default();
    add(&mut rig, layout, None);
    if let Some(upper) = layout.upper_body() {
        add(&mut rig, &upper, Some(0));
    }
    rig.sprawl = layout.parts.sprawl;
    rig.slither = layout.parts.slither;
    rig.winds = layout.parts.winds;
    rig.swims = layout.parts.fins;
    rig.jelly = layout.parts.jelly != shared::body::Jelly::None;
    rig.floating = layout.parts.floating;
    if layout.parts.wings.folding() {
        rig.swept = Kind::of(layout).swept();
    }
    rig.on_its_back = arthropods::back_height(layout);
    rig.on_its_belly = arthropods::belly_height(layout);
    rig.posture = super::posture::posture_of(layout);
    rig.amble = !rig.sprawl
        && layout.parts.feet == Feet::Plantigrade
        && layout.limbs().any(|limb| limb.role == Role::Foreleg);
    rig
}

/// One body's joints; `on` the joint its trunk hangs from (a taur's lower trunk).
fn add(rig: &mut Rig, layout: &Layout, on: Option<usize>) {
    let upper = on.is_some();
    let first = if upper { BodyPart::UPPER } else { 0 };
    let push = |rig: &mut Rig, part, parent, from, to, role, bone| {
        rig.joints.push(RigJoint {
            part: first + part,
            parent,
            from,
            to,
            role,
            side: None,
            bone,
            nth: 0,
            upper,
        });
        rig.joints.len() - 1
    };
    let spine = &layout.spine;
    let neck_base = neck_root(layout);
    let (trunk, rear) = match (layout.parts.slither || layout.parts.winds) && !upper {
        true => super::coils::coils(rig, layout, neck_base, on),
        false => {
            let from = point(spine.at(0));
            let trunk = push(
                rig,
                BodyPart::TRUNK,
                on,
                from,
                neck_base,
                JointRole::Trunk,
                0,
            );
            (trunk, trunk)
        }
    };
    if layout.head.length > 0 {
        let chin = point(layout.chin());
        let neck = push(
            rig,
            BodyPart::NECK,
            Some(trunk),
            neck_base,
            chin,
            JointRole::Neck,
            0,
        );
        // Up to the crown, or along a measured head to its nose.
        let end = match layout.head.shape {
            Some(shape) => {
                let nose = shape.rings[shape.rings.len() - 1];
                HeadAxes::of(layout, &shape).at(nose.along as f32, 0.0, 0.0)
            }
            None => chin + Vec3::Y * layout.head.length as f32,
        };
        push(
            rig,
            BodyPart::HEAD,
            Some(neck),
            chin,
            end,
            JointRole::Head,
            0,
        );
    }
    limbs(rig, layout, first, [trunk, rear], upper);
    feathered(rig, layout, first, trunk);
    if layout.parts.tail > 0 && !upper {
        let path = tail_path(layout, layout.parts.tail as f32);
        let mut parent = rear;
        for (bone, pair) in path.windows(2).enumerate() {
            let part = BodyPart::tail(bone);
            parent = push(
                rig,
                part,
                Some(parent),
                pair[0].0,
                pair[1].0,
                JointRole::Tail,
                bone,
            );
        }
    }
}

/// The bones of wings (a bird's, a bat's, a dragon's), folded, the first hanging from the trunk; their part the
/// trunk's too.
fn feathered(rig: &mut Rig, layout: &Layout, first: u32, trunk: usize) {
    let before = rig.joints.len();
    for joint in wing_joints(layout) {
        let on = joint.on.and_then(|on| {
            (rig.joints[before..].iter())
                .position(|hung| {
                    (hung.side, hung.nth) == (Some(joint.side), joint.pair)
                        && hung.role == JointRole::Feathered(on)
                })
                .map(|at| before + at)
        });
        rig.joints.push(RigJoint {
            part: first + BodyPart::TRUNK,
            parent: on.or(Some(trunk)),
            from: joint.from,
            to: joint.to,
            role: JointRole::Feathered(joint.bone),
            side: Some(joint.side),
            bone: 0,
            nth: joint.pair,
            upper: first > 0,
        });
    }
}

/// Each limb's bones, the first hanging from the trunk: from its last bone, a winding
/// one's hind legs.
fn limbs(rig: &mut Rig, layout: &Layout, first: u32, [trunk, rear]: [usize; 2], upper: bool) {
    let mut seen: Vec<(Role, shared::body::Side)> = Vec::new();
    for (slot, limb) in layout.limbs.iter().enumerate() {
        let Some(limb) = limb else {
            continue;
        };
        let nth = seen
            .iter()
            .filter(|&&(role, side)| role == limb.role && side == limb.side)
            .count();
        seen.push((limb.role, limb.side));
        let joints = layout.joints(limb);
        let mut parent = match limb.role {
            Role::Hindleg => rear,
            _ => trunk,
        };
        for (bone, pair) in joints.windows(2).enumerate() {
            rig.joints.push(RigJoint {
                part: first + BodyPart::limb(slot, bone),
                parent: Some(parent),
                from: point(pair[0]),
                to: point(pair[1]),
                role: JointRole::Limb(limb.role),
                side: Some(limb.side),
                bone,
                nth,
                upper,
            });
            parent = rig.joints.len() - 1;
        }
    }
}
