use super::*;
use crate::common::Rig;

/// Where each joint of a rig is and its bone ends, in this pose.
pub(super) fn posed(rig: &Rig, pose: &Pose) -> Vec<[Vec3; 2]> {
    let mut places: Vec<(Vec3, Quat)> = Vec::new();
    for (at, joint) in rig.joints.iter().enumerate() {
        let (from, turn) = joint
            .parent
            .map_or((pose.lift, Quat::IDENTITY), |parent| places[parent]);
        let place = from + turn * rig.rest_local(at);
        places.push((place, turn * pose.turns[at]));
    }
    (places.iter().zip(&rig.joints))
        .map(|((at, turn), joint)| [*at, *at + *turn * (joint.to - joint.from)])
        .collect()
}

#[test]
fn an_ooze_sinks_and_spreads_as_it_dies() {
    assert_eq!(sagged(0.0), Vec3::ONE);
    let (half, dead) = (sagged(0.5), sagged(1.0));
    assert!(half.y < 1.0 && dead.y < half.y && dead.y > 0.2);
    assert!(dead.x > half.x && half.x > 1.0);
    assert_eq!(dead.x, dead.z);
}

#[test]
fn a_body_is_left_alone_once_it_lies_still() {
    let mut world = World::new();
    let [first, second] = [(); 2].map(|()| world.spawn_empty().id());
    // Still falling: posed each frame, though its model hasn't changed.
    assert!(!lies_still(Some(&LiesStill(first)), Some(first), 0.9));
    assert!(!lies_still(None, Some(first), 1.0));
    assert!(lies_still(Some(&LiesStill(first)), Some(first), 1.0));
    // A new model has joints of its own, at rest.
    assert!(!lies_still(Some(&LiesStill(first)), Some(second), 1.0));
}
