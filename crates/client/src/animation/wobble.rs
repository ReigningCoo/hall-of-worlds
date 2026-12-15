//! An ooze's or a slime's wobble (Bestiary plan PR 14): it has no bones to bend,
//! so its one bone is squashed and stretched instead, keeping its bulk. Moving, it
//! slumps and rises once a stride; standing, it quivers slowly. Reduce Motion keeps
//! it still (`apply`).

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::stride::Walker;

/// How far it slumps and rises as it moves, and quivers standing (shares of its height).
const SLUMP: f32 = 0.14;
const QUIVER: f32 = 0.03;
/// Seconds a quiver takes.
const QUIVER_SECONDS: f32 = 2.4;

/// The scale for its root joint now: taller is thinner, as the same jelly.
/// `idle` is false while frozen for the debug API, keeping only the stride's part.
pub(super) fn wobble(walker: &Walker, seconds: f32, idle: bool) -> Vec3 {
    let slump = SLUMP * walker.moving * (TAU * walker.phase).sin();
    let quiver = match idle {
        true => {
            let still = 1.0 - walker.moving;
            QUIVER * still * (TAU * seconds / QUIVER_SECONDS + walker.seed).sin()
        }
        false => 0.0,
    };
    squash(slump + quiver)
}

/// Stretched up by `share` of its height (squashed when below 0), its width
/// following so its bulk stays the same.
pub(super) fn squash(share: f32) -> Vec3 {
    let tall = (1.0 + share).max(0.2);
    let wide = 1.0 / tall.sqrt();
    Vec3::new(wide, tall, wide)
}

#[cfg(test)]
mod tests;
