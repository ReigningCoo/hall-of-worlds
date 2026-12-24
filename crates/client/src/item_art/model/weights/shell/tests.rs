use shared::creature::CreatureKind;

use super::super::super::rig::rig_of;
use super::super::Weigher;
use super::*;
use crate::item_art::body::arthropods::trunk_of_shell;
use crate::item_art::hand::Grips;

const ALL: [CreatureKind; 5] = [
    CreatureKind::GiantAnt,
    CreatureKind::GiantBeetle,
    CreatureKind::GiantCentipede,
    CreatureKind::GiantScorpion,
    CreatureKind::GiantSpider,
];

fn share_of(rig: &Rig, (joints, shares): Weights, role: JointRole) -> f32 {
    (joints.iter().zip(shares))
        .filter(|(joint, _)| rig.joints[usize::from(**joint)].role == role)
        .map(|(_, share)| share)
        .sum()
}

#[test]
fn no_plate_bends_with_a_leg() {
    // Only where a leg comes out of it, inside the leg.
    for kind in ALL {
        let layout = Layout::of(kind).expect("a body");
        let rig = rig_of(&layout);
        let weigher = Weigher::of(&rig, &layout, Grips::default());
        let corners: Vec<Vec3> = trunk_of_shell(&layout).into_iter().flatten().collect();
        let bent = (corners.iter())
            .filter(|at| share_of(&rig, weigher.at(**at), JointRole::Limb(Role::JointedLeg)) > 0.3)
            .count();
        let share = bent as f32 / corners.len() as f32;
        assert!(share < 0.03, "{kind:?}: {share} of it");
    }
}

#[test]
fn each_leg_bone_moves_with_its_own_joint() {
    for kind in ALL {
        let layout = Layout::of(kind).expect("a body");
        let rig = rig_of(&layout);
        let weigher = Weigher::of(&rig, &layout, Grips::default());
        for (at, joint) in rig.joints.iter().enumerate() {
            if joint.role != JointRole::Limb(Role::JointedLeg) {
                continue;
            }
            let (joints, shares) = weigher.at(joint.from.lerp(joint.to, 0.5));
            assert_eq!(
                (usize::from(joints[0]), shares[0]),
                (at, 1.0),
                "{}",
                joint.name()
            );
        }
    }
}

#[test]
fn a_scorpions_sting_goes_with_the_end_of_its_tail() {
    let layout = Layout::of(CreatureKind::GiantScorpion).expect("a body");
    let rig = rig_of(&layout);
    let shell = Shell::of(&rig, &layout).expect("a shell");
    let tip = (rig.joints.iter()).rposition(|joint| joint.role == JointRole::Tail);
    let end = *tail_line(&layout).last().expect("a tail");
    assert_eq!(shell.joint_at(end, f32::MAX), tip);
}
