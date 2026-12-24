use bevy::prelude::*;
use shared::creature::CreatureKind;

use super::super::body::Body;
use super::super::walk;
use super::lie;
use crate::animation::pose::Pose;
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
    assert_eq!(trunk, 12, "{kind:?}");
    assert!(rig.slither);
    (Body::of(&rig), rig.joints.len())
}

#[test]
fn a_snake_has_no_legs_and_a_chain_of_trunk_bones() {
    for kind in [CreatureKind::Viper, CreatureKind::Python] {
        let (body, _) = snake(kind);
        assert!(body.slither && body.legs.is_empty() && body.arms.is_empty());
        assert_eq!(body.coils.len(), 11, "{kind:?}");
        assert!(!body.tail.is_empty(), "{kind:?}");
        assert!(body.reach > 100.0, "{kind:?}");
    }
}

#[test]
fn a_snake_lies_in_curves_behind_its_straight_forebody_moving_or_not() {
    let (body, joints) = snake(CreatureKind::Python);
    let mut walker = Walker::new(0.0);
    walker.phase = 0.3;
    for moving in [1.0, 0.0] {
        walker.moving = moving;
        let pose = walk(&body, joints, &walker, &mut Vec::new());
        // The root (the forebody) is never turned, so the head keeps its way.
        assert_eq!(pose.turns[0], Quat::IDENTITY);
        let turns = body.coils.iter().map(|&at| pose.turns[at]);
        let bent: Vec<f32> = turns
            .map(|turn| turn.angle_between(Quat::IDENTITY))
            .collect();
        assert!(bent.iter().filter(|angle| **angle > 0.1).count() >= 7);
        // No joint so sharp that the body would fold there.
        assert!(bent.iter().all(|angle| *angle < 1.0), "{bent:?}");
    }
}

#[test]
fn dead_it_turns_over_along_its_own_length() {
    let (body, joints) = snake(CreatureKind::Viper);
    let mut pose = Pose::rest(joints);
    lie(&mut pose, &body, &Walker::new(0.0), std::f32::consts::PI);
    let mut turned = pose.turns[0];
    for &bone in body.coils.iter().chain(&body.tail) {
        turned *= pose.turns[bone];
        // Its belly up, its length still on the ground.
        assert!((turned * Vec3::Y).y < -0.99);
        assert!((turned * Vec3::Z).y.abs() < 0.01);
    }
}

#[test]
fn it_lies_to_both_sides_of_its_place() {
    let rig = rig_for_tests(CreatureKind::Python);
    let body = Body::of(&rig);
    for turn in 0..8 {
        let mut walker = Walker::new(0.0);
        walker.phase = turn as f32 / 8.0;
        let pose = walk(&body, rig.joints.len(), &walker, &mut Vec::new());
        let mut placed: Vec<Mat4> = Vec::new();
        for (at, joint) in rig.joints.iter().enumerate() {
            let lift = joint.parent.map_or(pose.lift, |_| Vec3::ZERO);
            let local = Mat4::from_rotation_translation(pose.turns[at], rig.rest_local(at) + lift);
            placed.push(joint.parent.map_or(local, |parent| placed[parent] * local));
        }
        let middle = placed.iter().map(|at| at.w_axis.x).sum::<f32>() / placed.len() as f32;
        assert!(middle.abs() < 120.0, "{turn}: {middle}");
    }
}

#[test]
fn it_keeps_its_bends_when_it_stops_and_sets_off() {
    let (body, _) = snake(CreatureKind::Python);
    let mut walker = Walker::new(0.0);
    walker.wave = body.wave;
    let (mut at, mut before) = (Vec3::ZERO, 0.0);
    for frame in 0..240 {
        // Setting off, then stopping.
        if (60..160).contains(&frame) {
            at.x += 20.0;
        }
        walker.advance(at, 0.0, 1.0, body.reach, 1.0 / 60.0, false);
        let went = (walker.phase - before).rem_euclid(1.0);
        assert!(went < 0.02, "{frame}: {went}");
        before = walker.phase;
    }
    assert!(before > 0.0);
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
