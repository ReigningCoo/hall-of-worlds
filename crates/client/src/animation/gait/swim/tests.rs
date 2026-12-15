use bevy::prelude::*;
use shared::body::{FISH_HEAD, Fish, NONE, Parts};

use super::super::body::Body;
use super::super::walk;
use crate::animation::stride::Walker;
use crate::item_art::rig_of_layout_for_tests;

fn fish() -> (Body, usize) {
    let layout = Fish {
        body: 380,
        girth: (40, 85),
        hover: 60,
        head: (110, 0, &FISH_HEAD),
    }
    .layout(Parts {
        fins: true,
        slither: true,
        ..NONE
    });
    let rig = rig_of_layout_for_tests(&layout);
    assert!(rig.swims && rig.slither);
    (Body::of(&rig), rig.joints.len())
}

#[test]
fn a_fish_has_no_limbs_and_a_chain_of_trunk_bones() {
    let (body, _) = fish();
    assert!(body.swims && body.legs.is_empty() && body.arms.is_empty());
    assert_eq!(body.coils.len(), 5);
    assert!(body.reach > 50.0);
}

#[test]
fn a_swimming_fish_beats_its_tail_most_and_holds_still_standing() {
    let (body, joints) = fish();
    let mut walker = Walker::new(0.0);
    walker.moving = 1.0;
    let angle = |turn: Quat| turn.to_axis_angle().1.abs();
    // Over a stroke, the hindmost bone swings further than the first.
    let (mut front, mut back) = (0.0f32, 0.0f32);
    for step in 0..20 {
        walker.phase = step as f32 / 20.0;
        let pose = walk(&body, joints, &walker, &mut Vec::new());
        assert_eq!(pose.turns[0], Quat::IDENTITY, "the forebody keeps its way");
        front = front.max(angle(pose.turns[body.coils[0]]));
        back = back.max(angle(pose.turns[*body.coils.last().unwrap()]));
    }
    assert!(back > front * 2.0, "{back} against {front}");
    walker.moving = 0.0;
    let still = walk(&body, joints, &walker, &mut Vec::new());
    assert!(still.turns.iter().all(|turn| *turn == Quat::IDENTITY));
}
