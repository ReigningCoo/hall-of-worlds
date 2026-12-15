use super::*;
use crate::common::rig::RigJoint;

fn rig() -> Rig {
    let joint = |role, side, from: Vec3, to: Vec3, parent| RigJoint {
        part: 0,
        parent,
        from,
        to,
        role,
        side,
        bone: 0,
        nth: 0,
        upper: false,
    };
    Rig {
        joints: vec![
            joint(JointRole::Trunk, None, Vec3::ZERO, Vec3::Z * 100.0, None),
            joint(
                JointRole::Wing,
                Some(shared::body::Side::Left),
                Vec3::new(-10.0, 0.0, 90.0),
                Vec3::new(-30.0, 0.0, -10.0),
                Some(0),
            ),
            joint(
                JointRole::Wing,
                Some(shared::body::Side::Right),
                Vec3::new(10.0, 0.0, 90.0),
                Vec3::new(30.0, 0.0, -10.0),
                Some(0),
            ),
        ],
        ..Rig::default()
    }
}

fn beat() -> Beat {
    Beat {
        seconds: 10.0,
        now: 0.0,
        seed: 0.0,
        still: false,
    }
}

#[test]
fn a_flyer_rises_and_lifts_both_wings_up() {
    let rig = rig();
    let mut pose = Pose::rest(3);
    let mut aloft = 0.0;
    fly(&mut pose, &rig, Some(Flight::High), &mut aloft, beat());
    assert!(aloft > HIGH * 0.99, "{aloft}");
    assert!(pose.lift.y > HIGH * 0.99);
    // Each wing's tip, turned about its pivot, goes up.
    for wing in [1, 2] {
        let joint = &rig.joints[wing];
        let tip = pose.turns[wing] * (joint.to - joint.from);
        assert!(tip.y > 1.0, "wing {wing} {tip}");
    }
}

#[test]
fn landed_it_settles_and_folds() {
    let rig = rig();
    let mut pose = Pose::rest(3);
    let mut aloft = LOW;
    fly(&mut pose, &rig, Some(Flight::Landed), &mut aloft, beat());
    assert!(aloft < 1.0);
    assert_eq!(pose, Pose::rest(3));
}
