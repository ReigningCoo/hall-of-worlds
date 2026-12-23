use shared::creature::CreatureKind;

use super::*;
use crate::item_art::rig_for_tests;

/// Which way each joint's bone points with a kind's posture, from its rest place.
fn carried(kind: CreatureKind, free: f32) -> (Rig, Pose, Vec<Quat>) {
    let rig = rig_for_tests(kind);
    let mut pose = Pose::rest(rig.joints.len());
    carry(&mut pose, &Body::of(&rig), &rig, free);
    let mut ways: Vec<Quat> = Vec::new();
    for (at, joint) in rig.joints.iter().enumerate() {
        let on = joint.parent.map_or(Quat::IDENTITY, |up| ways[up]);
        ways.push(on * pose.turns[at]);
    }
    (rig, pose, ways)
}

#[test]
fn a_human_and_a_beast_stand_as_they_did() {
    for kind in [
        CreatureKind::Human,
        CreatureKind::Wolf,
        CreatureKind::Centaur,
    ] {
        let (rig, pose, _) = carried(kind, 1.0);
        assert_eq!(pose, Pose::rest(rig.joints.len()), "{kind:?}");
    }
}

#[test]
fn a_goblin_stoops_with_its_feet_flat_and_its_eyes_ahead() {
    let (rig, pose, ways) = carried(CreatureKind::Goblin, 1.0);
    let trunk = ways[0] * Vec3::Y;
    assert!(trunk.z > 0.3, "{trunk}");
    assert!(pose.lift.y < 0.0);
    for (at, joint) in rig.joints.iter().enumerate() {
        let level = ways[at].angle_between(Quat::IDENTITY);
        match joint.role {
            JointRole::Head => assert!(level < 0.05, "{level}"),
            JointRole::Limb(Role::Leg) if joint.bone == 2 => assert!(level < 1e-3, "{level}"),
            _ => {}
        }
    }
}

#[test]
fn busy_limbs_point_where_they_did() {
    let (rig, pose, ways) = carried(CreatureKind::Orc, 0.0);
    assert_eq!(pose.lift, Vec3::ZERO);
    for (at, joint) in rig.joints.iter().enumerate() {
        if matches!(joint.role, JointRole::Limb(_)) {
            let off = ways[at].angle_between(Quat::IDENTITY);
            assert!(off < 1e-3, "{at}: {off}");
        }
    }
}
