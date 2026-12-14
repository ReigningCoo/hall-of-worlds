use bevy::prelude::*;
use shared::creature::CreatureKind;

use super::super::body::Body;
use super::super::walk;
use crate::animation::stride::Walker;
use crate::common::rig::JointRole;
use crate::item_art::rig_for_tests;

fn snake(kind: CreatureKind) -> (Body, usize) {
    let rig = rig_for_tests(kind);
    let trunk = rig
        .joints
        .iter()
        .filter(|j| j.role == JointRole::Trunk)
        .count();
    assert_eq!(trunk, 6, "{kind:?}");
    assert!(rig.slither);
    (Body::of(&rig), rig.joints.len())
}

#[test]
fn a_snake_has_no_legs_and_a_chain_of_trunk_bones() {
    for kind in [CreatureKind::Viper, CreatureKind::Python] {
        let (body, _) = snake(kind);
        assert!(body.slither && body.legs.is_empty() && body.arms.is_empty());
        assert_eq!(body.coils.len(), 5, "{kind:?}");
        assert!(!body.tail.is_empty(), "{kind:?}");
        assert!(body.reach > 100.0, "{kind:?}");
    }
}

#[test]
fn a_moving_snake_bends_behind_its_straight_forebody_and_lies_still_standing() {
    let (body, joints) = snake(CreatureKind::Python);
    let mut walker = Walker::new(0.0);
    walker.phase = 0.3;
    walker.moving = 1.0;
    let moving = walk(&body, joints, &walker, &mut Vec::new());
    // The root (the forebody) is never turned, so the head keeps its way.
    assert_eq!(moving.turns[0], Quat::IDENTITY);
    let bent = body
        .coils
        .iter()
        .filter(|&&at| moving.turns[at] != Quat::IDENTITY);
    assert!(bent.count() >= 4);
    walker.moving = 0.0;
    let still = walk(&body, joints, &walker, &mut Vec::new());
    assert!(still.turns.iter().all(|turn| *turn == Quat::IDENTITY));
}

#[test]
fn the_wave_runs_back_along_the_body_as_it_moves() {
    let (body, joints) = snake(CreatureKind::Viper);
    let mut walker = Walker::new(0.0);
    walker.moving = 1.0;
    let at = |phase: f32, walker: &mut Walker| {
        walker.phase = phase;
        walk(&body, joints, walker, &mut Vec::new()).turns[body.coils[1]]
    };
    let (a, b) = (at(0.0, &mut walker), at(0.25, &mut walker));
    assert_ne!(a, b, "the bends move on with the phase");
}
