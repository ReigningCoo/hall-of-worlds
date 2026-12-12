use shared::creature::CreatureKind;

use super::*;
use crate::item_art::rig_for_tests;

#[test]
fn a_shake_jitters_the_trunk_and_dies_away() {
    let rig = rig_for_tests(CreatureKind::Human);
    let body = Body::of(&rig);
    let count = rig.joints.len();
    let early = shake_pose(&body, count, 0.02).expect("shaking");
    let late = shake_pose(&body, count, SHAKE * 0.9).expect("still shaking");
    let turned = |action: &Action| action.trunk.angle_between(Quat::IDENTITY);
    assert!(turned(&early.0) > 0.01, "jitters: {}", turned(&early.0));
    assert!(turned(&late.0) < turned(&early.0) * 0.5, "dies away");
    let middle = shake_pose(&body, count, SHAKE / 2.0).expect("shaking");
    assert!(middle.0.lift.z > 0.0, "lifts");
    assert!(shake_pose(&body, count, SHAKE).is_none());
    assert!(shake_pose(&body, count, -0.1).is_none());
}
