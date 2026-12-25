//! World Gates' light in the wilderness: less from a broken one.

use bevy::prelude::*;

use super::looks::BrokenLooks;
use super::stone::GateStoneOf;
use crate::common::LightSource;

/// How far a whole World Gate's light reaches in the wilderness, in cells
/// (owner), and a dark one's sputtering.
pub(super) const GATE_LIGHT_RADIUS: u32 = 8;
const DARK_RADIUS: u32 = 3;

/// How far a gate's light reaches with `share` of its water there.
fn radius(share: f32) -> u32 {
    DARK_RADIUS + ((GATE_LIGHT_RADIUS - DARK_RADIUS) as f32 * share).floor() as u32
}

/// Keeps each gate's light by its look.
pub(super) fn dim_lights(
    time: Res<Time>,
    looks: Res<BrokenLooks>,
    mut lights: Query<(&GateStoneOf, &mut LightSource)>,
) {
    for (stone, mut light) in &mut lights {
        let wanted = LightSource {
            radius: radius(looks.light(stone.place, &time)),
            ..*light
        };
        light.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests;
