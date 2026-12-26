use shared::creature::CreatureKind;

use super::*;
use crate::common::rig::WingBone;
use crate::item_art::rig_for_tests;

fn beat() -> Beat {
    Beat {
        seconds: 10.0,
        now: 0.0,
        seed: 0.0,
        still: false,
        free: 1.0,
    }
}

#[test]
fn a_flyer_rises_and_spreads_both_wings() {
    let rig = rig_for_tests(CreatureKind::Bat);
    let mut pose = Pose::rest(rig.joints.len());
    let mut aloft = 0.0;
    fly(&mut pose, &rig, Some(Flight::High), &mut aloft, beat());
    assert!(aloft > HIGH * 0.99, "{aloft}");
    assert!(pose.lift.y > HIGH * 0.99);
    // Each upper arm, turned about the shoulder, goes out from the body.
    let arms: Vec<usize> = (0..rig.joints.len())
        .filter(|at| rig.joints[*at].role == JointRole::Feathered(WingBone::Arm))
        .collect();
    assert_eq!(arms.len(), 2);
    for arm in arms {
        let joint = &rig.joints[arm];
        let bone = joint.to - joint.from;
        let open = pose.turns[arm] * bone;
        assert!(open.x.abs() > bone.length() * 0.8, "{open}");
    }
}

#[test]
fn landed_it_settles_and_folds() {
    let rig = rig_for_tests(CreatureKind::Bat);
    let rest = Pose::rest(rig.joints.len());
    let mut pose = rest.clone();
    let mut aloft = LOW;
    fly(&mut pose, &rig, Some(Flight::Landed), &mut aloft, beat());
    assert!(aloft < 1.0);
    assert_eq!(pose, rest);
}
