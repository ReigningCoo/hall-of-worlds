use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::ranged::Family;

use super::super::shot::{Shot, shot_of};
use super::*;
use crate::common::wield::{Held, Wield};
use crate::item_art::rig_for_tests;

fn at(stage: Stage) -> ShotMoment {
    ShotMoment {
        weight: 1.0,
        stage,
        since: 0.3,
    }
}

/// Where the trunk's and arm's turns take a thing held upright (+y) at rest.
fn held_up(action: &Action, chain: &Chain) -> Vec3 {
    let turn = (chain.joints.iter().take(3))
        .fold(action.trunk, |turn, &at| turn * action.turns[at].unwrap());
    turn * Vec3::Y
}

#[test]
fn a_drawn_bow_stays_upright_held_out_ahead() {
    let rig = rig_for_tests(CreatureKind::Human);
    let body = Body::of(&rig);
    let held = [Wield {
        side: Side::Left,
        held: Held::Ranged(Family::Bow),
    }];
    let aimed = shot_of(&held, &body).unwrap();
    assert_eq!(aimed.shot, Shot::Bow);
    let action = shooting(aimed, &at(Stage::Draw(1.0)), &body, rig.joints.len());
    let arm = arm_on(&body, Side::Left).unwrap();
    assert!(arm.joints.len() >= 3, "{:?}", arm.joints);
    let up = held_up(&action, arm);
    assert!(up.y > 0.99, "{up:?}");
    // The other hand draws the string.
    let draw = arm_on(&body, Side::Right).unwrap();
    assert!(action.turns[draw.joints[1]].is_some());
}

#[test]
fn every_shot_moves_between_its_stages() {
    let rig = rig_for_tests(CreatureKind::Human);
    let body = Body::of(&rig);
    for family in Family::ALL {
        let held = [Wield {
            side: Side::Right,
            held: Held::Ranged(family),
        }];
        let aimed = shot_of(&held, &body).unwrap();
        let pose = |stage| shooting(aimed, &at(stage), &body, rig.joints.len());
        let main = arm_on(&body, Side::Right).unwrap().joints[0];
        let turned = |stage| pose(stage).turns[main].unwrap();
        let ready = turned(Stage::Draw(0.0));
        let aiming = turned(Stage::Draw(1.0));
        assert!(ready.angle_between(aiming) > 0.2, "{family:?} raised");
        let back = turned(Stage::Reload(1.0));
        assert!(back.angle_between(ready) < 1e-3, "{family:?} ready again");
    }
    let _ = Ability::RangedAttack;
}

#[test]
fn a_blowgun_points_ahead_at_the_mouth() {
    let rig = rig_for_tests(CreatureKind::Human);
    let body = Body::of(&rig);
    let held = [Wield {
        side: Side::Right,
        held: Held::Ranged(Family::Blowgun),
    }];
    let aimed = shot_of(&held, &body).unwrap();
    let action = shooting(aimed, &at(Stage::Draw(1.0)), &body, rig.joints.len());
    let along = held_up(&action, arm_on(&body, Side::Right).unwrap());
    assert!(along.z > 0.999, "{along:?}");
}
