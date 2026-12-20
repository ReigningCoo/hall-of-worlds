//! Fog a spell left (magic plan PR 11, `SpellNews::Clouds`; steam at
//! `fog::STEAM`, the Fog spell thinner, fog plan PR 4): a few pale puffs over
//! each cell, steam grey and Fog a cooler white, fainter as the fog is
//! thinner, fading as it clears (until fog plan PR 5's layer). A trap going
//! off (traps plan PR 8, `SpellNews::TrapBurst`) leaves the same puffs in
//! its burst's colour: fire, spores or dust.

use bevy::prelude::*;
use shared::fog::FogDensity;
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
const STEAM: LinearRgba = LinearRgba::new(0.75, 0.78, 0.8, 1.0);

/// The Fog spell's cooler, whiter tint.
const FOG: LinearRgba = LinearRgba::new(0.86, 0.9, 0.95, 1.0);

/// Spell fog `density` thick: steam's grey at `fog::STEAM`, else Fog's tint,
/// as opaque as the fog is thick.
pub(super) fn fog_colour(density: FogDensity) -> LinearRgba {
    let tint = if density == shared::fog::STEAM {
        STEAM
    } else {
        FOG
    };
    tint.with_alpha(f32::from(density) / f32::from(shared::fog::STEAM))
}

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
