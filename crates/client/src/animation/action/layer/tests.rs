use super::*;
use crate::item_art::rig_for_tests;
use shared::creature::CreatureKind;

fn close(a: Quat, b: Quat) -> bool {
    a.angle_between(b) < 1e-3
}

#[test]
fn nothing_changes_at_no_weight_and_taken_joints_are_reached_at_full() {
    let rig = rig_for_tests(CreatureKind::Human);
    let count = rig.joints.len();
    let arm = rig.named("arm.right.0").expect("an arm");
    let mut action = Action::new(count, 0);
    action.set(arm, Quat::from_rotation_x(-1.0));
    let mut pose = Pose::rest(count);
    action.over(&mut pose, &rig, 0.0);
    assert_eq!(pose, Pose::rest(count));
    action.over(&mut pose, &rig, 1.0);
    assert!(close(pose.turns[arm], Quat::from_rotation_x(-1.0)));
    let mut half = Pose::rest(count);
    action.over(&mut half, &rig, 0.5);
    assert!(close(half.turns[arm], Quat::from_rotation_x(-0.5)));
}

#[test]
fn turning_the_root_trunk_leaves_the_legs_where_walking_had_them() {
    let rig = rig_for_tests(CreatureKind::Human);
    let count = rig.joints.len();
    let leg = rig.named("leg.left.0").expect("a leg");
    let arm = rig.named("arm.left.0").expect("an arm");
    let mut pose = Pose::rest(count);
    pose.turn(leg, Quat::from_rotation_x(-0.4));
    let leg_before = pose.turns[0] * pose.turns[leg];
    let mut action = Action::new(count, 0);
    action.trunk = Quat::from_rotation_y(0.5);
    action.over(&mut pose, &rig, 1.0);
    // In the model's space the leg is as it was, but the arm went with the trunk.
    assert!(close(pose.turns[0] * pose.turns[leg], leg_before));
    assert!(close(
        pose.turns[0] * pose.turns[arm],
        Quat::from_rotation_y(0.5)
    ));
}
