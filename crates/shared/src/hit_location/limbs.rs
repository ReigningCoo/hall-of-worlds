//! Limbs' parts, bone by bone: arms (with their shoulders), legs (with their
//! knees), beasts' fore and hind legs, and a spider's or scorpion's legs whole.

use super::part::{Facing, HitPart, PartKind};
use super::trunk::area;
use crate::body::{Bone, Layout, Limb, Role, Wings};

pub(super) fn limbs(layout: &Layout, parts: &mut Vec<HitPart>) {
    for limb in layout.limbs() {
        let joints = layout.joints(limb);
        let bones: Vec<(Bone, [i32; 3], [i32; 3])> = limb
            .bones
            .iter()
            .flatten()
            .zip(joints.windows(2))
            .map(|(bone, ends)| (*bone, ends[0], ends[1]))
            .collect();
        if bones.is_empty() {
            continue;
        }
        let mut found = Vec::new();
        let mut add = |kind, facing, from: usize, to: usize, extra: u32| {
            found.extend(over(limb, &bones[from..to], kind, facing, extra));
        };
        let last = bones.len() - 1;
        let foot = area(limb.foot, bones[last].0.end_radius.max(10) * 2);
        match limb.role {
            Role::Arm | Role::WingArm => {
                parts.push(shoulder(limb, bones[0]));
                // The upper arm, the hand at the end (with three bones or more),
                // and the forearm between.
                let hand = if last >= 2 { last } else { bones.len() };
                add(PartKind::UpperArm, Facing::All, 0, 1, 0);
                if last >= 1 {
                    add(PartKind::Forearm, Facing::All, 1, hand, 0);
                }
                add(PartKind::Hand, Facing::All, hand, bones.len(), 0);
            }
            Role::Leg => {
                add(PartKind::Thigh, Facing::All, 0, 1, 0);
                parts.push(knee(limb, bones[0]));
                if last >= 2 {
                    add(PartKind::Shin, Facing::All, 1, last, 0);
                }
                add(PartKind::Foot, Facing::All, last.max(1), bones.len(), foot);
            }
            // It walks on its wings: each is one place, from the shoulder to the ground.
            Role::Foreleg if layout.parts.wings == Wings::Walked => {
                add(
                    PartKind::Wing,
                    Facing::All,
                    0,
                    bones.len(),
                    super::wings::folded(layout),
                );
            }
            Role::Foreleg | Role::Hindleg => {
                let (kinds, facing) = if limb.role == Role::Foreleg {
                    (
                        [PartKind::ForeUpper, PartKind::ForeLower, PartKind::ForeFoot],
                        Facing::All,
                    )
                } else {
                    (
                        [PartKind::HindUpper, PartKind::HindLower, PartKind::HindFoot],
                        Facing::Rear,
                    )
                };
                add(kinds[0], facing, 0, 1, 0);
                if last >= 2 {
                    add(kinds[1], facing, 1, last, 0);
                }
                add(kinds[2], facing, last.max(1), bones.len(), foot);
            }
            Role::JointedLeg => add(PartKind::Leg, Facing::All, 0, bones.len(), 0),
        }
        parts.extend(found);
    }
}

/// A part over these bones: from the lowest to the highest point they reach
/// (by their thickness), as big as their lengths by their widths (plus `extra`).
fn over(
    limb: &Limb,
    bones: &[(Bone, [i32; 3], [i32; 3])],
    kind: PartKind,
    facing: Facing,
    extra: u32,
) -> Option<HitPart> {
    let mut low = i32::MAX;
    let mut high = i32::MIN;
    let mut size = extra;
    for (bone, from, to) in bones {
        let thick = bone.radius.max(bone.end_radius);
        low = low.min(from[1].min(to[1]) - thick);
        high = high.max(from[1].max(to[1]) + thick);
        size += area(bone.span, bone.radius + bone.end_radius);
    }
    (low <= high).then_some(HitPart {
        kind,
        side: Some(limb.side),
        facing,
        low: low.max(0),
        high,
        size,
    })
}

/// The shoulder: round the top of the upper arm.
fn shoulder(limb: &Limb, upper: (Bone, [i32; 3], [i32; 3])) -> HitPart {
    let (bone, root, _) = upper;
    HitPart {
        kind: PartKind::Shoulder,
        side: Some(limb.side),
        facing: Facing::All,
        low: root[1] - bone.radius,
        high: root[1] + bone.radius,
        size: area(2 * bone.radius, 2 * bone.radius),
    }
}

/// The knee: round the thigh's lower end.
fn knee(limb: &Limb, thigh: (Bone, [i32; 3], [i32; 3])) -> HitPart {
    let (bone, _, end) = thigh;
    let round = bone.end_radius.max(10);
    HitPart {
        kind: PartKind::Knee,
        side: Some(limb.side),
        facing: Facing::All,
        low: (end[1] - round).max(0),
        high: end[1] + round,
        size: area(2 * round, 2 * round),
    }
}
