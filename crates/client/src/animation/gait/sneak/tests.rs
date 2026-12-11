use shared::creature::CreatureKind;

use super::*;
use crate::item_art::rig_for_tests;

fn crouched(kind: CreatureKind, weight: f32) -> (Body, Pose) {
    let rig = rig_for_tests(kind);
    let body = Body::of(&rig);
    let mut pose = Pose::rest(rig.joints.len());
    sneak(&mut pose, &body, &rig, weight);
    (body, pose)
}

#[test]
fn a_person_crouches_lowered_with_the_arms_raised() {
    let (body, pose) = crouched(CreatureKind::Human, 1.0);
    let leg = body.legs.iter().find(|leg| !leg.upper).expect("a leg");
    assert!((pose.lift.y + crouch_drop(leg.reach, BEND)).abs() < 1e-3);
    for arm in body.arms.iter().filter(|arm| arm.nth == 0) {
        // The upper arm no longer hangs.
        let points = pose.turns[arm.joints[0]] * Vec3::NEG_Y;
        assert!(points.angle_between(Vec3::NEG_Y) > 0.5, "{:?}", arm.side);
    }
}

#[test]
fn not_sneaking_changes_nothing() {
    let rig = rig_for_tests(CreatureKind::Human);
    let (_, pose) = crouched(CreatureKind::Human, 0.0);
    assert_eq!(pose, Pose::rest(rig.joints.len()));
}

#[test]
fn a_beast_only_lowers_itself() {
    let rig = rig_for_tests(CreatureKind::Wolf);
    let (body, pose) = crouched(CreatureKind::Wolf, 1.0);
    assert!(!crouches(&body));
    assert!(pose.lift.y < 0.0);
    assert_eq!(pose.turns, Pose::rest(rig.joints.len()).turns);
}

#[test]
fn a_sneakers_elbows_stand_out_from_the_body() {
    let (body, pose) = crouched(CreatureKind::Human, 1.0);
    for arm in body.arms.iter().filter(|arm| arm.nth == 0) {
        let points = pose.turns[arm.joints[0]] * Vec3::NEG_Y;
        let outwards = match arm.side {
            shared::body::Side::Left => points.x,
            _ => -points.x,
        };
        assert!(outwards > 0.2, "{:?}: {points}", arm.side);
        // Raised only a little: still pointing mostly down.
        assert!(points.y < -0.7, "{:?}: {points}", arm.side);
    }
}
