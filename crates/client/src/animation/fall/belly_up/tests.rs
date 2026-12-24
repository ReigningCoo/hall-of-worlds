use shared::body::Layout;
use shared::creature::CreatureKind;

use super::*;
use crate::item_art::rig_of_layout_for_tests;

/// Where each joint of a rig is and its bone ends, in this pose.
fn posed(rig: &Rig, pose: &Pose) -> Vec<[Vec3; 2]> {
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

fn dead(kind: CreatureKind, fallen: f32) -> (Rig, Vec<[Vec3; 2]>) {
    let rig = rig_of_layout_for_tests(&Layout::of(kind).expect("a body"));
    let back = rig.on_its_back.expect("ends on its back");
    let mut pose = Pose::rest(rig.joints.len());
    belly_up(&mut pose, &rig, back, fallen);
    let places = posed(&rig, &pose);
    (rig, places)
}

#[test]
fn it_ends_on_its_back_with_its_legs_drawn_in_over_it() {
    for kind in [
        CreatureKind::GiantAnt,
        CreatureKind::GiantSpider,
        CreatureKind::GiantScorpion,
    ] {
        let (rig, places) = dead(kind, 1.0);
        let trunk = places[0][0].y;
        for (joint, [from, to]) in rig.joints.iter().zip(&places) {
            assert!(
                from.y > 0.0 && to.y > 0.0,
                "{kind:?} {}: {from} {to}",
                joint.name()
            );
            if joint.role == JointRole::Limb(Role::JointedLeg) && joint.bone == 2 {
                assert!(to.y > trunk, "{kind:?}: a foot in the air");
                let stood = joint.to.x.abs();
                assert!(
                    to.x.abs() < stood * 0.5,
                    "{kind:?}: drawn in, {} of {stood}",
                    to.x
                );
            }
        }
    }
}

#[test]
fn it_begins_standing() {
    let (rig, places) = dead(CreatureKind::GiantAnt, 0.0);
    for (joint, [from, _]) in rig.joints.iter().zip(places) {
        assert!(from.distance(joint.from) < 0.1);
    }
}
