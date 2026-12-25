use shared::body::Layout;
use shared::creature::CreatureKind;

use super::*;
use crate::animation::fall::tests::posed;
use crate::item_art::rig_of_layout_for_tests;

const KINDS: [CreatureKind; 2] = [CreatureKind::Drider, CreatureKind::ScorpionMan];

fn dead(kind: CreatureKind, fallen: f32) -> (Rig, Vec<[Vec3; 2]>) {
    let rig = rig_of_layout_for_tests(&Layout::of(kind).expect("a body"));
    let belly = rig.on_its_belly.expect("ends on its belly");
    let mut pose = Pose::rest(rig.joints.len());
    sunk(&mut pose, &rig, belly, fallen);
    let places = posed(&rig, &pose);
    (rig, places)
}

#[test]
fn it_ends_on_the_ground_with_its_legs_along_it() {
    for kind in KINDS {
        let (rig, places) = dead(kind, 1.0);
        for (joint, [from, to]) in rig.joints.iter().zip(&places) {
            let name = joint.name();
            let arm = matches!(joint.role, JointRole::Limb(Role::Arm));
            // Arms hang loose under the person.
            assert!(arm || to.y > 0.0, "{kind:?} {name}: {to}");
            if joint.role == JointRole::Limb(Role::JointedLeg) && joint.bone == 2 {
                assert!(from.y < 100.0 && to.y < 100.0, "{kind:?} {name}: {to}");
            }
            if joint.role == JointRole::Head {
                assert!(to.y < 400.0, "{kind:?}: its head is down, {to}");
            }
        }
        // Its belly touches the ground.
        let stood = rig.joints[0].from.y;
        let belly = rig.on_its_belly.expect("a belly");
        assert!((places[0][0].y - (stood - belly)).abs() < 0.1);
    }
}

#[test]
fn it_begins_standing() {
    for kind in KINDS {
        let (rig, places) = dead(kind, 0.0);
        for (joint, [from, _]) in rig.joints.iter().zip(places) {
            assert!(from.distance(joint.from) < 0.1);
        }
    }
}

#[test]
fn others_fall_as_they_did() {
    for kind in [CreatureKind::Centaur, CreatureKind::GiantSpider] {
        let rig = rig_of_layout_for_tests(&Layout::of(kind).expect("a body"));
        assert_eq!(rig.on_its_belly, None, "{kind:?}");
    }
}
