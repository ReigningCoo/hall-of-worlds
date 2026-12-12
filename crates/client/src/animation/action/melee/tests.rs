use bevy::prelude::*;
use shared::creature::CreatureKind;

use super::*;
use crate::common::Rig;
use crate::item_art::rig_for_tests;

fn person() -> (Rig, Body) {
    let rig = rig_for_tests(CreatureKind::Human);
    let body = Body::of(&rig);
    (rig, body)
}

fn chosen(moves: Move, side: Side, both: bool) -> Chosen {
    Chosen { moves, side, both }
}

/// Where the arm's upper bone points, in the trunk's space.
fn arm_points(action: &Action, body: &Body, side: Side) -> Vec3 {
    let arm = arm_on(body, side).expect("an arm");
    action.turns[arm.joints[0]].expect("taken") * Vec3::NEG_Y
}

#[test]
fn an_overhead_blow_starts_raised_and_ends_ahead() {
    let (rig, body) = person();
    let count = rig.joints.len();
    let blow = chosen(Move::Overhead, Side::Right, false);
    let wound = arm_points(&melee(blow, 0.0, &body, count), &body, Side::Right);
    let struck = arm_points(&melee(blow, 1.0, &body, count), &body, Side::Right);
    assert!(wound.y > 0.5, "raised: {wound}");
    assert!(struck.z > 0.5 && struck.y < wound.y, "ahead: {struck}");
}

#[test]
fn a_slash_sweeps_across_the_body() {
    let (rig, body) = person();
    let count = rig.joints.len();
    // The right arm, on the -x side, starts out to its side and ends across.
    let cut = chosen(Move::Slash, Side::Right, false);
    let wound = arm_points(&melee(cut, 0.0, &body, count), &body, Side::Right);
    let struck = arm_points(&melee(cut, 1.0, &body, count), &body, Side::Right);
    assert!(wound.x < struck.x, "{wound} then {struck}");
}

#[test]
fn a_two_handed_blow_takes_both_arms_and_one_handed_only_one() {
    let (rig, body) = person();
    let count = rig.joints.len();
    let left = arm_on(&body, Side::Left).expect("an arm").joints[0];
    let one = melee(chosen(Move::Slash, Side::Right, false), 0.5, &body, count);
    let both = melee(chosen(Move::Slash, Side::Right, true), 0.5, &body, count);
    assert!(one.turns[left].is_none());
    assert!(both.turns[left].is_some());
    // A punch keeps the other fist up.
    let punch = melee(chosen(Move::Punch, Side::Right, false), 0.5, &body, count);
    assert!(punch.turns[left].is_some());
}

#[test]
fn a_bite_takes_the_neck_and_a_kick_a_leg() {
    let rig = rig_for_tests(CreatureKind::Wolf);
    let body = Body::of(&rig);
    let count = rig.joints.len();
    let bite = melee(chosen(Move::Bite, Side::Right, false), 1.0, &body, count);
    assert!(body.necks.iter().any(|&at| bite.turns[at].is_some()));
    let (rig, person) = person();
    let kick = melee(
        chosen(Move::Kick, Side::Right, false),
        1.0,
        &person,
        rig.joints.len(),
    );
    let leg = rig.named("leg.right.0").expect("a leg");
    assert!(kick.turns[leg].is_some());
}

#[test]
fn a_raised_shield_faces_forwards() {
    let (rig, body) = person();
    let count = rig.joints.len();
    let guard = melee(chosen(Move::Guard, Side::Left, false), 1.0, &body, count);
    let arm = arm_on(&body, Side::Left).expect("an arm");
    let [upper, fore] = [arm.joints[0], arm.joints[1]].map(|at| guard.turns[at].expect("taken"));
    // A hanging hand's shield faces +z; the forearm lies across, the face ahead.
    let face = upper * fore * Vec3::Z;
    assert!(face.z > 0.9, "{face}");
    let forearm = upper * fore * Vec3::NEG_Y;
    assert!(forearm.x < -0.9, "across, to the right: {forearm}");
}

#[test]
fn a_punch_is_drawn_back_after_striking() {
    let (rig, body) = person();
    let count = rig.joints.len();
    let punch = chosen(Move::Punch, Side::Right, false);
    let elbow = arm_on(&body, Side::Right).expect("an arm").joints[1];
    let bend = |stroke| melee(punch, stroke, &body, count).turns[elbow].unwrap();
    assert!(bend(1.0).to_axis_angle().1 < 0.1, "straight as it lands");
    assert!(bend(2.0).to_axis_angle().1 > 1.5, "bent again after");
    // A slash stays struck through.
    let slash = chosen(Move::Slash, Side::Right, false);
    assert_eq!(
        melee(slash, 2.0, &body, count),
        melee(slash, 1.0, &body, count)
    );
}
