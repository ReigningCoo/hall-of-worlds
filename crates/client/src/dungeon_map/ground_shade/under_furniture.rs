//! The patches under furniture: one under a whole piece, and one under each
//! leg or block of it standing on the floor. Barrels, beds, chests and the
//! like, drawn with decor, bring their own (`common::GroundShade`).

use bevy::prelude::*;

use super::super::furniture::floor_boxes;
use super::super::{CELL_SIZE, Shown};
use super::patch::{BLOCK_SOFT, Patch};
use crate::common::{CurrentDungeon, DrawnGround};

/// How dark it is under a whole piece, and under what of it stands on the
/// floor.
const WHOLE: f32 = 0.6;
const LEG: f32 = 0.5;

/// How far a leg's patch fades out past it, in cells.
const LEG_SOFT: f32 = 0.14;

/// The patches under every piece of furniture some of which is in sight.
pub(super) fn furniture_patches(
    dungeon: &CurrentDungeon,
    shown: &Shown,
    ground: &DrawnGround,
) -> Vec<Patch> {
    let Some(sight) = &shown.sight else {
        return Vec::new();
    };
    let mut patches = Vec::new();
    for piece in dungeon.level.furniture() {
        if !piece.cells().any(|(x, y)| sight.is_seen(x, y)) {
            continue;
        }
        let Some((whole, legs)) = floor_boxes(&dungeon.level, piece, ground.origin) else {
            continue;
        };
        patches.push(under(whole, BLOCK_SOFT, WHOLE));
        patches.extend(legs.into_iter().map(|leg| under(leg, LEG_SOFT, LEG)));
    }
    patches
}

/// The patch under a box of ground, in world units: still dark at its edge.
fn under(ground: Rect, soft: f32, dark: f32) -> Patch {
    let half = ground.half_size() / CELL_SIZE;
    let inner = (half - soft * 0.3).max(Vec2::ZERO);
    Patch::block(ground.center() / CELL_SIZE, inner, soft, dark)
}

#[cfg(test)]
mod tests;
