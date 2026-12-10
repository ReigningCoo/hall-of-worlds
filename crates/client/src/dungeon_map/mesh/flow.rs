//! Liquids on sloping ground: a liquid cell is draped over the ground with the
//! rest, so a river runs down with the land and neighbouring cells meet. Each
//! vertex of a liquid's surface is given how it flows there (`flow_at`): down
//! the slope of the ground round it, faster the steeper, worked out from the
//! ground's heights a cell either way so it changes smoothly from vertex to
//! vertex and neighbouring cells agree where they meet. Drawn by `liquid.wesl`.

use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::super::walls::{Layers, Scene};
use super::{Marks, Surface};
use crate::common::DRAWN_PER_16TH;

/// How fast water flows, in cells a second, on ground dropping one 16th of an
/// elevation a cell; twice as fast at two, four times at four, no faster.
/// Lava's look takes a share of it (`liquid::LiquidLook::flow`).
pub const SLOWEST_FLOW: f32 = 0.125;

/// The drop (16ths of an elevation a cell) at which water stops quickening.
const FASTEST_DROP: f32 = 4.0;

/// Below this drop water lies still; from it up to one 16th it starts.
const STILL_BELOW: f32 = 0.5;

/// The surfaces whose vertices are given their flow.
const FLOWING: [Surface; 4] = [
    Surface::Water,
    Surface::Lava,
    Surface::MurkyWater,
    Surface::Mud,
];

/// Water's speed, in cells a second, on ground dropping `drop` 16ths of an
/// elevation a cell.
pub fn speed_at(drop: f32) -> f32 {
    if drop <= STILL_BELOW {
        0.0
    } else if drop < 1.0 {
        SLOWEST_FLOW * (drop - STILL_BELOW) / (1.0 - STILL_BELOW)
    } else {
        SLOWEST_FLOW * drop.min(FASTEST_DROP)
    }
}

/// How water flows at `at` (world units), east and south in cells a second,
/// from `height` (the ground's, in world units, at a place).
pub fn flow_at(at: Vec3, height: impl Fn(Vec3) -> f32) -> Vec2 {
    let across = |offset: Vec3| (height(at + offset) - height(at - offset)) / 2.0;
    let rise = Vec2::new(across(Vec3::X * CELL_SIZE), across(Vec3::Z * CELL_SIZE));
    let drop = rise.length() / (CELL_SIZE * DRAWN_PER_16TH);
    match speed_at(drop) {
        0.0 => Vec2::ZERO,
        speed => -rise.normalize() * speed,
    }
}

/// Gives the liquid surfaces built since `marks` their flow.
pub(super) fn flow_liquid(layers: &mut Layers, marks: &Marks, scene: &Scene) {
    for surface in FLOWING {
        marks.each_of(layers, surface.index(), |builder, from| {
            builder.set_flow(from, |at| flow_at(at, |place| scene.surface(place)));
        });
    }
}

#[cfg(test)]
mod tests;
