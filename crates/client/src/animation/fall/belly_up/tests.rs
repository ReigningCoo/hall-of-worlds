use shared::body::Layout;
use shared::creature::CreatureKind;

use super::*;
use crate::animation::fall::tests::posed;
use crate::item_art::rig_of_layout_for_tests;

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
            // A head's bone goes up to a crown well above the head as drawn, which is no
            // higher than its back (`its_back_is_as_high_as_it_lies_on` in `item_art`).
            let ends = joint.role == JointRole::Head || to.y > -1.0;
            assert!(
                from.y > -1.0 && ends,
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

#[test]
fn its_back_is_on_the_ground() {
    for kind in [
        CreatureKind::GiantAnt,
        CreatureKind::GiantSpider,
        CreatureKind::GiantScorpion,
    ] {
        let (rig, places) = dead(kind, 1.0);
        let back = rig.on_its_back.expect("ends on its back");
        // Turned over about its root joint, its back is as far under it as it was above.
        let above = back - rig.joints[0].from.y;
        assert!((places[0][0].y - above).abs() < 0.1, "{kind:?}");
    }
}
