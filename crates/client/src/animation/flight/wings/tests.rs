use shared::creature::CreatureKind;

use super::super::{Beat, HIGH, fly};
use super::*;
use crate::item_art::rig_for_tests;
use shared::flight::Flight;

/// Where every joint's bone ends in this pose, by its place in the rig.
fn ends(rig: &Rig, pose: &Pose) -> Vec<Vec3> {
    let mut placed: Vec<(Vec3, Quat)> = Vec::new();
    (rig.joints.iter().enumerate())
        .map(|(at, joint)| {
            let (from, turn) = match joint.parent {
                Some(on) => {
                    let (at, turn) = placed[on];
                    (at + turn * (joint.from - rig.joints[on].from), turn)
                }
                None => (joint.from + pose.lift, Quat::IDENTITY),
            };
            let turn = turn * pose.turns[at];
            placed.push((from, turn));
            from + turn * (joint.to - joint.from)
        })
        .collect()
}

fn aloft(rig: &Rig, now: f32) -> Pose {
    let mut pose = Pose::rest(rig.joints.len());
    let at = Beat {
        seconds: 0.0,
        now,
        seed: 0.0,
        still: false,
        free: 1.0,
    };
    fly(&mut pose, rig, Some(Flight::High), &mut { HIGH }, at);
    pose
}

fn hands(rig: &Rig) -> Vec<usize> {
    (0..rig.joints.len())
        .filter(|at| rig.joints[*at].role == JointRole::Feathered(WingBone::Hand))
        .collect()
}

#[test]
fn wings_open_out_from_their_folds_alike() {
    for kind in [
        CreatureKind::Bat,
        CreatureKind::Crow,
        CreatureKind::Owl,
        CreatureKind::Duck,
    ] {
        let rig = rig_for_tests(kind);
        let folded = ends(&rig, &Pose::rest(rig.joints.len()));
        let open = ends(&rig, &aloft(&rig, 0.0));
        let [left, right] = hands(&rig)[..] else {
            panic!("{kind:?} has two wings");
        };
        assert!(open[left].x.abs() > folded[left].x.abs() * 3.0, "{kind:?}");
        assert!((open[left].x + open[right].x).abs() < 1.0, "{kind:?}");
        assert!((open[left].y - open[right].y).abs() < 1.0, "{kind:?}");
    }
}

#[test]
fn a_beat_goes_up_and_down() {
    let rig = rig_for_tests(CreatureKind::Pigeon);
    let hand = hands(&rig)[0];
    let heights: Vec<f32> = (0..16)
        .map(|step| ends(&rig, &aloft(&rig, step as f32 / 64.0))[hand].y - HIGH)
        .collect();
    let [low, high] = heights.iter().fold([f32::MAX, f32::MIN], |[low, high], y| {
        [low.min(*y), high.max(*y)]
    });
    let arm = &rig.joints[hand];
    assert!(high - low > (arm.to - arm.from).length(), "{low} to {high}");
}
