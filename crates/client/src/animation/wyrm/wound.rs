//! Wound round whoever it holds: its forebody in a turn about them, rising so that it
//! lies over itself, its neck up from there and its head over them. Lengths in
//! millimetres, angles in radians.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::about::State;
use super::bones::Bones;
use super::shape::{Shape, Way};

/// How wide its turn is from its middle, as a share of its bones' length (as its young are
/// smaller), and how much closer it squeezes with each breath.
const WIDE: f32 = 1.85;
const SQUEEZE: f32 = 0.05;
/// How many of its first bones are in the turn, and how many behind them ease into it.
const ROUND: usize = 10;
const INTO: usize = 5;
/// How steeply it rises round them.
const RISES: f32 = 0.2;
/// How its neck and head go from there: up, and round to look down at them.
const NECK: Way = Way {
    yaw: 0.35,
    up: 0.85,
};
const HEAD: Way = Way {
    yaw: 2.2,
    up: -0.45,
};
/// How far its head comes down as it bites.
const BITES: [Way; 2] = [
    Way {
        yaw: 0.75,
        up: 0.25,
    },
    Way { yaw: 1.9, up: -0.3 },
];

pub(super) fn wound(bones: &Bones, lies: &Shape, state: &State) -> Shape {
    let long = bones.row[1].long;
    let wide = long * WIDE * (1.0 - SQUEEZE * state.breath);
    let step = 2.0 * (long / (2.0 * wide)).min(1.0).asin();
    let mut shape = lies.clone();
    for (at, way) in shape.row.iter_mut().enumerate() {
        way.up = 0.0;
        if at < ROUND {
            way.yaw = (ROUND - 1 - at) as f32 * step + step / 2.0;
            // The last of them on the ground still.
            way.up = RISES * f32::from(u8::from(at + 2 < ROUND));
        } else {
            way.yaw *= ((at + 1 - ROUND) as f32 / INTO as f32).min(1.0);
        }
    }
    let on = shape.row[0].yaw;
    let bite = state.bite.0 * state.bite.1;
    let round = |rest: Way, bitten: Way| Way {
        yaw: on + rest.yaw + (bitten.yaw - rest.yaw) * bite,
        up: rest.up + (bitten.up - rest.up) * bite,
    };
    shape.neck = round(NECK, BITES[0]);
    shape.head = round(HEAD, BITES[1]);
    // The turn begins at their right side, going ahead.
    let side = Quat::from_rotation_y(-FRAC_PI_2) * Vec3::Z * wide;
    let from = state.prey.with_y(bones.root.y) + side.with_y(0.0);
    shape.root += from - shape.ends(bones)[ROUND];
    shape
}
