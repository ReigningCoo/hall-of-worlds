use shared::creature::CreatureKind;

use super::*;
use crate::animation::pose::Pose;
use crate::item_art::rig_for_tests;

#[test]
fn the_barb_goes_up_over_the_back_and_comes_down_further_forwards() {
    let rig = rig_for_tests(CreatureKind::Wyvern);
    let body = Body::of(&rig);
    assert!(body.trails);
    // Where the tail's end is.
    let end = |stroke: f32| {
        let mut action = Action::new(rig.joints.len(), 0);
        sting(&mut action, &body, stroke);
        let mut pose = Pose::rest(rig.joints.len());
        action.over(&mut pose, &rig, 1.0);
        let (mut turned, mut at) = (Quat::IDENTITY, rig.joints[body.tail[0]].from);
        for &joint in &body.tail {
            turned *= pose.turns[joint];
            at += turned * (rig.joints[joint].to - rig.joints[joint].from);
        }
        at
    };
    let (rest, wound, struck) = (
        rig.joints[*body.tail.last().unwrap()].to,
        end(0.0),
        end(1.0),
    );
    assert!(wound.y > rest.y + 800.0, "{rest} {wound}");
    assert!(struck.z > wound.z + 500.0, "{wound} {struck}");
}

#[test]
fn a_scorpions_tail_does_not_trail() {
    assert!(!Body::of(&rig_for_tests(CreatureKind::GiantScorpion)).trails);
}
