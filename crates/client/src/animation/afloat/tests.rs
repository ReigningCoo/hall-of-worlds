use shared::creature::CreatureKind::{Horse, Human};

use super::*;
use crate::item_art::rig_for_tests;

const WATER: f32 = -SURFACE_DROP / MODEL_SCALE;

fn water(deep: bool) -> InWater {
    InWater {
        deep,
        seconds: 10.0,
        now: 0.0,
    }
}

/// How high each joint of a posed rig is.
fn heights(rig: &Rig, pose: &Pose) -> Vec<f32> {
    let mut placed: Vec<Mat4> = Vec::new();
    for (at, joint) in rig.joints.iter().enumerate() {
        let lift = joint.parent.map_or(pose.lift, |_| Vec3::ZERO);
        let local = Mat4::from_rotation_translation(pose.turns[at], rig.rest_local(at) + lift);
        placed.push(joint.parent.map_or(local, |parent| placed[parent] * local));
    }
    (placed.iter()).map(|at| at.w_axis.y).collect()
}

#[test]
fn a_person_keeping_still_has_only_their_head_over_the_water() {
    let rig = rig_for_tests(Human);
    let body = Body::of(&rig);
    let mut pose = Pose::rest(rig.joints.len());
    let mut walker = Walker::new(0.0);
    float(&mut pose, (&rig, &body), &mut walker, water(true), 1.0);
    let heights = heights(&rig, &pose);
    let chin = heights[body.heads[0]];
    assert!((chin - WATER - CHIN_OVER).abs() < 1.0, "{chin}");
    for arm in &body.arms {
        assert!(heights[arm.joints[0]] < WATER, "shoulders under it");
    }
}

#[test]
fn a_person_swimming_lies_along_the_top_with_their_head_up() {
    let rig = rig_for_tests(Human);
    let body = Body::of(&rig);
    let mut pose = Pose::rest(rig.joints.len());
    let mut walker = Walker::new(0.0);
    walker.freeze(0.25, 1.0);
    float(&mut pose, (&rig, &body), &mut walker, water(true), 1.0);
    let heights = heights(&rig, &pose);
    let head = heights[body.heads[0]];
    assert!(head > WATER, "{head} over {WATER}");
    let feet = body
        .legs
        .iter()
        .map(|leg| heights[*leg.joints.last().unwrap()]);
    for foot in feet {
        assert!(
            (foot - WATER).abs() < 500.0,
            "{foot}: trailing, not hanging"
        );
    }
}

#[test]
fn a_beast_sinks_to_its_back_and_anyone_stands_up_again_on_land() {
    let rig = rig_for_tests(Horse);
    let body = Body::of(&rig);
    let mut walker = Walker::new(0.0);
    let mut pose = Pose::rest(rig.joints.len());
    float(&mut pose, (&rig, &body), &mut walker, water(true), 1.0);
    let spine = rig.joints[0].from.y + pose.lift.y;
    assert!((spine - WATER + SPINE_UNDER).abs() < 1.0, "{spine}");
    let mut pose = Pose::rest(rig.joints.len());
    float(&mut pose, (&rig, &body), &mut walker, water(false), 1.0);
    assert_eq!(pose, Pose::rest(rig.joints.len()));
}

#[test]
fn a_channel_one_cell_wide_is_jumped_and_not_swum() {
    use shared::dungeon::Cell;
    let mut level = Level::new(0, 0, 9, 9);
    for x in 0..9 {
        for y in 0..9 {
            let cell = match (x, y) {
                (1, _) => Cell::Water,
                (4..=6, 2..=6) => Cell::Water,
                _ => Cell::Floor,
            };
            level.set(x, y, cell);
        }
    }
    assert!(!out_of_depth(&level, 1, 4), "the channel");
    assert!(!out_of_depth(&level, 2, 4), "the bank");
    assert!(
        out_of_depth(&level, 5, 4) && out_of_depth(&level, 4, 2),
        "the pool"
    );
}
