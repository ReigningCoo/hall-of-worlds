//! What stands tall enough on a level to block lamps (shadows plan PR 6), for
//! `radiance`: tree trunks (wild and fruit, not stumps), standing barrels,
//! wardrobes and tall racks. Only what is seen or remembered, and nothing with
//! a light on or in it, which would block its own. For the look alone: sight
//! and the cell light never ask. Low furniture is left out, as the light is
//! 2D and a blocker's shadow runs on to the edge of the light.

use std::collections::HashSet;

use bevy::prelude::*;
use shared::clearance::TRUNK_RADIUS;
use shared::door::Side;
use shared::dungeon::{Cell, Level};
use shared::furniture::{Furniture, Piece};
use shared::spot::CELL_SPAN;
use shared::tree::TreeKind;

use super::super::furniture::{bottle_rack_height, material_colour, rack_height};
use super::super::{CELL_SIZE, Shown};
use super::{Daylight, FixedGlows};
use crate::common::{CurrentDungeon, DrawOrigin, DrawnGround};
use crate::plants::bark_colour;

/// A rack at least this tall blocks lamps.
const TALL: f32 = CELL_SIZE * 0.9;

/// Half a barrel's width, between its ends' and its belly's.
const BARREL: f32 = CELL_SIZE * 0.27;

/// How far a piece against a wall stands out from it, and in from its ends.
const DEEP: f32 = CELL_SIZE * 0.66;
const END: f32 = CELL_SIZE * 0.06;

/// Something blocking lamps: its rectangle on the ground (world `x`, `z`),
/// its colour (linear) for the light it gives back, and whether it stands
/// under the sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blocker {
    pub low: Vec2,
    pub high: Vec2,
    pub colour: Vec3,
    pub under_sky: bool,
}

/// Everything blocking lamps on the player's floor. Changes only when one
/// does.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct LampBlockers(pub Vec<Blocker>);

/// Works the blockers out again when the level, what is seen or remembered,
/// or the fixed lights change.
pub(super) fn follow_blockers(
    (dungeon, shown, heights): (Res<CurrentDungeon>, Res<Shown>, Res<DrawnGround>),
    (daylight, glows): (Res<Daylight>, Res<FixedGlows>),
    mut blockers: ResMut<LampBlockers>,
    mut built: Local<(u64, DrawOrigin)>,
) {
    let wanted = (shown.looks, heights.origin);
    if *built == wanted && !dungeon.is_changed() && !glows.is_changed() {
        return;
    }
    *built = wanted;
    let found = lamp_blockers(&dungeon, heights.origin, &daylight, &glows);
    blockers.set_if_neq(LampBlockers(found));
}

/// The level's blockers, drawn from `origin`.
fn lamp_blockers(
    dungeon: &CurrentDungeon,
    origin: DrawOrigin,
    daylight: &Daylight,
    glows: &FixedGlows,
) -> Vec<Blocker> {
    let level = &dungeon.level;
    let lit: HashSet<(i64, i64)> = glows.0.iter().map(|&(cell, ..)| cell).collect();
    let blocks = |cell: (i64, i64)| dungeon.remembered.is_seen(cell.0, cell.1);
    let (min_x, min_y, width, height) = level.bounds();
    let cells = (min_y..min_y + height).flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)));
    let trunks = cells
        .filter(|&(x, y)| level.stands_tree(x, y) && blocks((x, y)) && !lit.contains(&(x, y)))
        .map(|(x, y)| Blocker {
            under_sky: daylight.under_sky(level, x, y),
            ..trunk(level, (x, y), origin)
        });
    let pieces = level
        .furniture()
        .filter(|piece| piece.cells().any(blocks) && !piece.cells().any(|at| lit.contains(&at)))
        .filter_map(|piece| {
            let (low, high) = footprint(piece, origin)?;
            Some(Blocker {
                low,
                high,
                colour: material_colour(piece.material),
                under_sky: daylight.under_sky(level, piece.at.0, piece.at.1),
            })
        });
    trunks.chain(pieces).collect()
}

/// The trunk standing in a cell, as thick as the rules have it.
fn trunk(level: &Level, (x, y): (i64, i64), origin: DrawOrigin) -> Blocker {
    let spot = level.trunk_at(x, y);
    let middle = origin.units((spot.x, spot.y)) * CELL_SIZE;
    let half = Vec2::splat(TRUNK_RADIUS as f32 / CELL_SPAN as f32 * CELL_SIZE);
    let wild = level.cell(x, y) == Cell::Tree;
    let kind = level.tree_kind_at(x, y).filter(|_| wild);
    Blocker {
        low: middle - half,
        high: middle + half,
        colour: bark_colour(kind.unwrap_or(TreeKind::Oak)),
        under_sky: false,
    }
}

/// The ground a piece tall enough to block lamps covers, or `None` for any
/// other.
fn footprint(piece: &Piece, origin: DrawOrigin) -> Option<(Vec2, Vec2)> {
    let corner = origin.cell(piece.at.0, piece.at.1) * CELL_SIZE - Vec2::splat(CELL_SIZE / 2.0);
    let size = Vec2::new(f32::from(piece.size.0), f32::from(piece.size.1)) * CELL_SIZE;
    let tall = match piece.furniture {
        Furniture::Barrel { .. } => {
            let middle = corner + size / 2.0;
            let half = Vec2::splat(BARREL);
            return Some((middle - half, middle + half));
        }
        Furniture::Wardrobe { .. } => true,
        Furniture::CaskRack { .. } => rack_height(piece).is_some_and(|tall| tall >= TALL),
        // A spirit rack stands on a table, over the light.
        Furniture::BottleRack { .. } if !piece.furniture.stands_on_furniture() => {
            bottle_rack_height(piece).is_some_and(|tall| tall >= TALL)
        }
        _ => false,
    };
    tall.then(|| against_wall(piece.facing, corner, corner + size))
}

/// `low` to `high` cut down to a piece with its back to the wall, looking
/// `facing`: right up to the wall, so no light slips behind it.
fn against_wall(facing: Side, low: Vec2, high: Vec2) -> (Vec2, Vec2) {
    let along = Vec2::new(END, 0.0);
    let across = Vec2::new(0.0, END);
    match facing {
        Side::South => (low + along, Vec2::new(high.x, low.y + DEEP) - along),
        Side::North => (Vec2::new(low.x, high.y - DEEP) + along, high - along),
        Side::East => (low + across, Vec2::new(low.x + DEEP, high.y) - across),
        Side::West => (Vec2::new(high.x - DEEP, low.y) + across, high - across),
    }
}

#[cfg(test)]
mod tests;
