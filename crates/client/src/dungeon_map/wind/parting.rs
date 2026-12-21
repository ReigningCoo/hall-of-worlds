//! The creatures grass parts round: the `MOST_PARTING` tokens nearest the
//! player that are drawn with a base (player, mobs, companions), each as its
//! place and its base's radius in world units. Rounded so the material is
//! written only when one moves.

use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::super::sight_lines::MOST_PARTING;

/// Units across a cell in `shared::clearance` (creatures' circles).
const UNITS_PER_CELL: f32 = 240.0;
/// World units places are rounded to.
const STEP: f32 = 0.25;

/// A token standing on the level: where (world `x`, `z`) and how big its
/// base is (`Size::radius`, in units of 240 a cell).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Standing {
    pub(super) at: Vec2,
    pub(super) radius_units: i64,
}

/// The creatures to part grass round, nearest `centre` first.
pub(super) fn parting(mut standing: Vec<Standing>, centre: Vec2) -> Vec<Vec4> {
    standing.sort_by(|a, b| {
        let (a, b) = (a.at.distance_squared(centre), b.at.distance_squared(centre));
        a.total_cmp(&b)
    });
    standing
        .iter()
        .take(MOST_PARTING)
        .map(|one| {
            let at = (one.at / STEP).round() * STEP;
            let radius = one.radius_units as f32 / UNITS_PER_CELL * CELL_SIZE;
            Vec4::new(at.x, at.y, radius, 0.0)
        })
        .collect()
}
