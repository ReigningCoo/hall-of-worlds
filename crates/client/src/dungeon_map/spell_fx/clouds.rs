//! A trap going off (traps plan PR 8, `SpellNews::TrapBurst`): small puffs
//! over each cell in its burst's colour (fire, spores or dust), each a few
//! thin balls one in another so its edge is soft, laid over the scene so
//! that however many overlap it never burns out to white, and thinning as
//! they clear. Spells' fog (steam, the Fog spell) is drawn by `fog` since
//! fog plan PR 5.

use bevy::prelude::*;
use shared::spot::Spot;
use shared::trap::Burst;

use super::super::CELL_SIZE;
use super::paint::Paint;
use super::place::spot_drawn;
use crate::common::DrawnGround;

/// Puffs over a cell, and their size, in cells.
const PUFFS: usize = 4;
const PUFF: f32 = 0.34;

/// The balls in a puff, by their share of its size.
const BALLS: [f32; 3] = [1.0, 0.78, 0.55];

/// A trap's burst's colour, and how thick a ball of it is: fire orange,
/// spores yellow-green, dust brown. First guesses, to be judged in the game.
pub(super) fn burst_colour(burst: Burst) -> LinearRgba {
    match burst {
        Burst::Fire => LinearRgba::new(1.0, 0.3, 0.04, 0.09),
        Burst::Spores => LinearRgba::new(0.34, 0.42, 0.06, 0.06),
        Burst::Dust => LinearRgba::new(0.26, 0.2, 0.13, 0.07),
    }
}

/// A cloud over `cells` lasting `seconds`, in `colour`.
pub(super) fn cloud(
    paint: &mut Paint,
    ground: &DrawnGround,
    cells: &[(i64, i64)],
    (seconds, colour): (f32, LinearRgba),
) {
    let mut balls = Vec::with_capacity(cells.len() * PUFFS * BALLS.len());
    for &cell in cells {
        let middle = spot_drawn(ground, Spot::middle_of(cell), 0.35);
        for _ in 0..PUFFS {
            let off = Vec3::new(
                paint.random() - 0.5,
                paint.random() * 0.5,
                paint.random() - 0.5,
            );
            let at = Transform::from_translation(middle + off * CELL_SIZE);
            let size = PUFF * (0.7 + 0.6 * paint.random()) * CELL_SIZE;
            balls.extend(BALLS.map(|share| at.with_scale(Vec3::splat(size * share))));
        }
    }
    paint.mist(balls, colour, seconds);
}
