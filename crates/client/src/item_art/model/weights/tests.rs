use shared::body::Layout;
use shared::creature::CreatureKind;

use super::super::rig::rig_of;
use super::*;

/// Points all round a body, every 40 mm in a box round its joints.
fn around(rig: &Rig) -> Vec<Vec3> {
    let [low, high] = (rig.joints.iter())
        .flat_map(|joint| [joint.from, joint.to])
        .fold([Vec3::MAX, Vec3::MIN], |[low, high], at| {
            [low.min(at), high.max(at)]
        });
    let (low, high) = (low - 150.0, high + 150.0);
    let mut points = Vec::new();
    let mut x = low.x;
    while x <= high.x {
        let mut y = low.y;
        while y <= high.y {
            let mut z = low.z;
            while z <= high.z {
                points.push(Vec3::new(x, y, z));
                z += 40.0;
            }
            y += 40.0;
        }
        x += 40.0;
    }
    points
}

#[test]
fn weights_add_up_to_one_on_every_body() {
    for kind in [
        CreatureKind::Human,
        CreatureKind::Horse,
        CreatureKind::Centaur,
        CreatureKind::Drider,
    ] {
        let layout = Layout::at_size(kind).expect("a body");
        let rig = rig_of(&layout);
        let weigher = Weigher::new(&rig);
        for at in around(&rig) {
            let (joints, weights) = weigher.at(at);
            let total: f32 = weights.iter().sum();
            assert!((total - 1.0).abs() < 1e-5, "{kind:?} at {at}: {total}");
            for (joint, weight) in joints.iter().zip(weights) {
                assert!(weight >= 0.0 && usize::from(*joint) < rig.joints.len());
            }
        }
    }
}

#[test]
fn a_point_on_a_bone_far_from_its_joints_moves_with_it_alone() {
    let layout = Layout::at_size(CreatureKind::Human).expect("a body");
    let rig = rig_of(&layout);
    let weigher = Weigher::new(&rig);
    let forearm = rig.named("arm.left.1").expect("a forearm");
    let joint = &rig.joints[forearm];
    let middle = (joint.from + joint.to) / 2.0;
    let (joints, weights) = weigher.at(middle);
    assert_eq!((usize::from(joints[0]), weights[0]), (forearm, 1.0));
}

#[test]
fn the_elbow_is_shared_by_the_arms_two_bones() {
    let layout = Layout::at_size(CreatureKind::Human).expect("a body");
    let rig = rig_of(&layout);
    let weigher = Weigher::new(&rig);
    let forearm = rig.named("arm.left.1").expect("a forearm");
    let upper = rig.joints[forearm].parent.expect("an upper arm");
    let (joints, weights) = weigher.at(rig.joints[forearm].from + Vec3::Z * 30.0);
    let share = |joint: usize| {
        (joints.iter().zip(weights))
            .find(|(at, _)| usize::from(**at) == joint)
            .map_or(0.0, |(_, weight)| weight)
    };
    assert!((share(forearm) - share(upper)).abs() < 0.01);
    assert!(share(forearm) > 0.4);
}

#[test]
fn the_same_place_gets_the_same_weights() {
    let layout = Layout::at_size(CreatureKind::Horse).expect("a body");
    let rig = rig_of(&layout);
    let weigher = Weigher::new(&rig);
    for at in around(&rig).into_iter().step_by(97) {
        assert_eq!(weigher.at(at), weigher.at(at));
    }
}

/// The barrel is thicker than its legs: its belly is nearer a thigh than the spine.
#[test]
fn an_animals_belly_stays_with_its_trunk_when_a_leg_swings() {
    for kind in [CreatureKind::Cattle, CreatureKind::Horse, CreatureKind::Pig] {
        let layout = Layout::at_size(kind).expect("a body");
        let rig = rig_of(&layout);
        let weigher = Weigher::of(&rig, &layout, Grips::default());
        let ring = layout.spine.rings[layout.spine.rings.len() / 2];
        let [_, high, back] = layout.spine.base;
        let (low, along) = (high - ring.belly, back + ring.along);
        let (joints, weights) = weigher.at(Vec3::new(0.0, low as f32, along as f32));
        assert_eq!(rig.joints[joints[0] as usize].role, JointRole::Trunk);
        assert!(weights[0] > 0.95, "{kind:?}: {weights:?}");
    }
}
