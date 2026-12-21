use bevy::prelude::*;
use shared::creature::Acuity;
use shared::dungeon::{Cell, Level};
use shared::spot::{CELL_SPAN, Spot};

use super::hearing::{LISTEN_CELLS, Listener, best_share, gather, spot_of};
use super::own_steps::{OWN_STEP, own_step_cue};
use crate::common::SoundChannel;

/// An open room 60 × 3 cells, its middle row y = 1.
fn room() -> Level {
    let mut level = Level::new(0, 0, 60, 3);
    for x in 0..60 {
        for y in 0..3 {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn at(x: i64) -> Spot {
    Spot::middle_of((x, 1))
}

fn listener(x: i64, hearing: Acuity) -> Listener {
    Listener { at: at(x), hearing }
}

const EIGHT_CELLS: u32 = 8 * CELL_SPAN as u32;

#[test]
fn the_loudest_listener_decides() {
    let level = room();
    let far = [listener(20, Acuity::Normal)];
    assert_eq!(best_share(&level, at(0), EIGHT_CELLS, &far), 0);
    let with_a_friend = [listener(20, Acuity::Normal), listener(2, Acuity::Normal)];
    assert_eq!(best_share(&level, at(0), EIGHT_CELLS, &with_a_friend), 750);
    let keen = [listener(4, Acuity::Normal), listener(4, Acuity::Keen)];
    assert!(best_share(&level, at(0), EIGHT_CELLS, &keen) > 500);
    assert_eq!(best_share(&level, at(0), EIGHT_CELLS, &[]), 0);
}

#[test]
fn only_those_near_the_player_listen() {
    let me = listener(0, Acuity::Poor);
    let near = listener(LISTEN_CELLS, Acuity::Keen);
    let far = listener(LISTEN_CELLS + 1, Acuity::Keen);
    let all = gather(Some(me), [near, far]);
    assert_eq!(all, vec![me, near]);
    assert!(gather(None, [near]).is_empty());
}

#[test]
fn a_place_in_cells_is_its_spot() {
    assert_eq!(spot_of(Vec3::new(2.0, 3.0, 0.0)), Spot::middle_of((2, 3)));
}

#[test]
fn own_steps_are_ambience_unmarked_and_effects_marked_while_sneaking() {
    let walking = own_step_cue(at(3), 1200, false);
    assert_eq!(walking.key, OWN_STEP);
    assert_eq!(walking.channel, Some(SoundChannel::Ambience));
    assert!(!walking.mark);
    assert_eq!(walking.loudness, Some(1200));
    let sneaking = own_step_cue(at(3), 300, true);
    assert_eq!(sneaking.channel, Some(SoundChannel::Effects));
    assert!(sneaking.mark);
    assert_eq!(sneaking.at, Some(Vec3::new(3.0, 1.0, 0.0)));
}
