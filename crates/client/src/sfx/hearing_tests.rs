use bevy::prelude::*;
use shared::spot::Spot;

use super::hearing::spot_of;
use super::own_steps::own_step_cue;
use crate::common::SoundChannel;

fn at(x: i64) -> Spot {
    Spot::middle_of((x, 1))
}

#[test]
fn a_place_in_cells_is_its_spot() {
    assert_eq!(spot_of(Vec3::new(2.0, 3.0, 0.0)), Spot::middle_of((2, 3)));
}

#[test]
fn own_steps_are_ambience_unmarked_and_effects_marked_while_sneaking() {
    let walking = own_step_cue("step.grass", at(3), 1200, false);
    assert_eq!(walking.key, "step.grass");
    assert_eq!(walking.channel, Some(SoundChannel::Ambience));
    assert!(!walking.mark);
    assert_eq!(walking.loudness, Some(1200));
    let sneaking = own_step_cue("step.grass", at(3), 300, true);
    assert_eq!(sneaking.channel, Some(SoundChannel::Effects));
    assert!(sneaking.mark);
    assert_eq!(sneaking.at, Some(Vec3::new(3.0, 1.0, 0.0)));
}
