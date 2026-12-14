//! Clouds of steam a spell left (magic plan PR 11, `SpellNews::Clouds`): a
//! few pale puffs over each cell, fading as the cloud clears. A trap going
//! off (traps plan PR 8, `SpellNews::TrapBurst`) leaves the same puffs in
//! its burst's colour: fire, spores or dust.

use bevy::prelude::*;
use shared::spot::Spot;
use shared::trap::Burst;

use super::super::CELL_SIZE;
use super::fade::Grow;
use super::paint::Paint;
use super::place::spot_drawn;
use crate::common::DrawnGround;

/// Puffs over a cell, and their size, in cells.
const PUFFS: usize = 3;
const PUFF: f32 = 0.55;

/// Steam's pale grey.
pub(super) const STEAM: LinearRgba = LinearRgba::new(0.75, 0.78, 0.8, 1.0);

/// A trap's burst's colour: fire bright orange, spores yellow-green, dust
/// brown.
pub(super) fn burst_colour(burst: Burst) -> LinearRgba {
    match burst {
        Burst::Fire => LinearRgba::new(2.4, 0.9, 0.15, 1.0),
        Burst::Spores => LinearRgba::new(0.6, 0.7, 0.2, 1.0),
        Burst::Dust => LinearRgba::new(0.45, 0.36, 0.25, 1.0),
    }
}

/// A cloud over `cell` lasting `seconds`, in `colour`.
pub(super) fn cloud(
    paint: &mut Paint,
    ground: &DrawnGround,
    cell: (i64, i64),
    (seconds, colour): (f32, LinearRgba),
) {
    let ball = paint.shared().ball;
    let middle = spot_drawn(ground, Spot::middle_of(cell), 0.5);
    for _ in 0..PUFFS {
        let off = Vec3::new(
            paint.random() - 0.5,
            paint.random() * 0.4,
            paint.random() - 0.5,
        );
        let size = PUFF * (0.8 + 0.4 * paint.random()) * CELL_SIZE;
        let transform =
            Transform::from_translation(middle + off * CELL_SIZE).with_scale(Vec3::splat(size));
        paint.fading(ball.clone(), transform, colour, (seconds, Grow::Steady));
    }
}
