use shared::creature::CreatureKind;

use super::*;
use crate::item_art::rig_for_tests;

fn person() -> (crate::common::Rig, Body) {
    let rig = rig_for_tests(CreatureKind::Human);
    let body = Body::of(&rig);
    (rig, body)
}

#[test]
fn it_chambers_then_pushes_through_with_the_sole_leading() {
    let (rig, body) = person();
    let leg = leg_on(&body, Side::Right, &[Role::Leg]).expect("a leg");
    let pose = |swing| {
        let mut action = Action::new(rig.joints.len(), 0);
        kick(&mut action, &body, Side::Right, swing);
        action
    };
    let chambered = pose(0.0);
    let pushed = pose(1.0);
    let bend = |action: &Action| action.turns[leg.joints[1]].expect("a knee");
    // Bent at the knee first, nearly straight once pushed through.
    assert!(bend(&chambered).to_axis_angle().1 > 1.5);
    assert!(bend(&pushed).to_axis_angle().1 < 0.3);
    // The foot flexed up only as it pushes, the trunk leaning back.
    let foot = leg.joints[2];
    assert!(pushed.turns[foot].expect("a foot").to_axis_angle().1 > 0.3);
    assert!((pushed.trunk * Vec3::Y).z < 0.0, "leaning back");
    assert!(pushed.lift.z > 0.0, "hip forwards");
}

#[test]
fn it_draws_back_after() {
    let near = |a: Key, b: Key| (a.thigh - b.thigh).abs() + (a.knee - b.knee).abs() < 1e-4;
    assert!(near(key_at(0.0), CHAMBER));
    assert!(near(key_at(1.0), PUSH));
    assert!(near(key_at(2.0), RECOVER));
    assert!(near(key_at(5.0), RECOVER));
}
