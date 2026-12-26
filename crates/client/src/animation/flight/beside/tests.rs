use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::flight::Flight;
use shared::sheet::DragonForm;

use super::super::{Beat, Manner, fly};
use super::*;
use crate::item_art::rig_of_layout_for_tests;

fn rig(form: DragonForm) -> Rig {
    rig_of_layout_for_tests(&Layout::in_form(CreatureKind::Dragon, Some(form)).unwrap())
}

fn flown(rig: &Rig, now: f32) -> Pose {
    let mut pose = Pose::rest(rig.joints.len());
    let at = Beat {
        seconds: 0.0,
        now,
        seed: 0.0,
        still: false,
        free: 1.0,
    };
    let mut aloft = Manner::of(rig).high;
    fly(&mut pose, rig, Some(Flight::High), &mut aloft, at);
    pose
}

/// How each joint is turned in all.
fn whole(rig: &Rig, pose: &Pose) -> Vec<Quat> {
    let mut whole: Vec<Quat> = Vec::new();
    for (at, joint) in rig.joints.iter().enumerate() {
        let on = joint.parent.map_or(Quat::IDENTITY, |parent| whole[parent]);
        whole.push(on * pose.turns[at]);
    }
    whole
}

#[test]
fn every_pair_opens_wide_with_its_fingers_spread_in_a_fan() {
    for (form, pairs) in [(DragonForm::Winged, 1), (DragonForm::FourWinged, 2)] {
        let rig = rig(form);
        let turns = whole(&rig, &flown(&rig, 0.0));
        let way = |bone: WingBone, pair: usize| {
            let at = (rig.joints.iter())
                .position(|joint| {
                    (joint.role, joint.side, joint.nth)
                        == (JointRole::Feathered(bone), Some(Side::Left), pair)
                })
                .unwrap();
            (turns[at] * (rig.joints[at].to - rig.joints[at].from)).normalize()
        };
        for pair in 0..pairs {
            assert!(way(WingBone::Arm, pair).x > 0.7);
            let out: Vec<f32> = (0..4)
                .map(|nth| way(WingBone::Finger(nth), pair).x)
                .collect();
            assert!(out.is_sorted_by(|a, b| a > b), "{form:?} {pair}: {out:?}");
        }
    }
}

#[test]
fn it_flies_over_its_own_height_and_beats_slower_than_a_bird() {
    let manner = Manner::of(&rig(DragonForm::Winged));
    assert!(manner.large && manner.beats < 2.0);
    assert!((2000.0..4000.0).contains(&manner.high), "{manner:?}");
    let bat = crate::item_art::rig_for_tests(CreatureKind::Bat);
    assert!(!Manner::of(&bat).large);
}

#[test]
fn it_beats_hard_low_and_glides_now_and_then_high() {
    let all = |up: f32| (0..70).map(move |tenth| strength(tenth as f32 / 10.0, 0.0, up));
    assert!(all(0.0).all(|strength| strength == 1.0));
    assert!(all(1.0).any(|strength| strength < 0.2));
    assert!(all(1.0).any(|strength| strength > 0.95));
}
