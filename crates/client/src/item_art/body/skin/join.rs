//! Where a taur's person stands on its beast: the beast's coat rises round the hips in
//! one sweep and ends in an even edge about the waist, just outside the person's skin and
//! inside whatever they wear, so the two bodies never cut through each other in sight.

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::Layout;

use super::super::Shaped;
use super::blend::{Blend, Solid};
use super::torso::Torso;
use super::{Skin, is_animal, ringed, solids};

/// Columns from the middle of the front round one side to the middle of the back.
const COLUMNS: usize = 12;
/// How far down from level each row is seen from the middle of the waist, in degrees.
const DOWN: [f32; 7] = [0.0, 11.0, 21.0, 31.0, 41.0, 50.0, 58.0];
/// How far above the beast's back the edge is and how soft the sweep up to it, in half
/// the hips' width.
const ABOVE: f32 = 0.04;
/// How far the edge dips from the back to the front, in degrees.
const DIP: f32 = 30.0;
const SOFT: f32 = 0.8;
/// How far the coat stands off the person's skin at its edge, how many rows on it is all
/// the sweep's, how far the edge is turned in, and how far its foot is sunk into the beast.
const OFF: f32 = 3.0;
const CLOSE: f32 = 3.0;
const EDGE: f32 = 20.0;
const SUNK: f32 = 8.0;

/// The sweep of the coat, nothing for a body with no person standing on it.
pub(in crate::item_art::body) fn taur_join(layout: &Layout) -> Shaped {
    let Some(upper) = layout.upper_body() else {
        return Shaped::default();
    };
    let mut blend = match is_animal(layout) {
        true => solids(layout),
        false => {
            let mut trunk = Blend::default();
            ringed::trunk(&mut trunk, layout);
            trunk
        }
    };
    let hips = upper.spine.hips.half.0 as f32;
    let [_, low, z] = upper.spine.base.map(|at| at as f32);
    // Up the back of the person until out of the beast.
    let behind = z - upper.spine.hips.half.1 as f32;
    let back = (0..60)
        .map(|step| low + step as f32 * 10.0)
        .find(|y| blend.outside(Vec3::new(0.0, *y, behind)) > 0.0)
        .unwrap_or(low);
    blend.add(Solid::Torso(Box::new(Torso::plain(&upper))), hips * SOFT);
    let skin = Skin(blend);
    let person = Skin::person(&upper);
    let middle = Vec3::new(0.0, back + hips * ABOVE, z);
    let on = |row: usize, column: usize| {
        let (across, ahead) = (column as f32 / COLUMNS as f32 * PI).sin_cos();
        let (down, level) = (DOWN[row] + DIP * (1.0 + ahead) / 2.0)
            .to_radians()
            .sin_cos();
        let way = Vec3::new(across * level, -down, ahead * level);
        let far = skin.leaves(middle, way, hips * 6.0);
        // Close about the waist at its edge.
        let close = (person.leaves(middle, way, hips * 6.0) + OFF).min(far);
        let share = (row as f32 / CLOSE).min(1.0);
        let share = share * share * (3.0 - 2.0 * share);
        let at = middle + way * (close + (far - close) * share);
        let mut out = skin.way_out(at, 6.0);
        if column == 0 || column == COLUMNS {
            out.x = 0.0;
        }
        (at, out.normalize_or(way), way)
    };
    // The edge itself, turned in to the person's skin.
    let mut rows = vec![std::array::from_fn(|column| {
        let (at, _, way) = on(0, column);
        (at - way.with_y(0.15) * EDGE, Vec3::Y)
    })];
    rows.extend((0..DOWN.len()).map(|row| {
        std::array::from_fn::<_, { COLUMNS + 1 }, _>(|column| {
            let (at, out, _) = on(row, column);
            let sunk = if row + 1 == DOWN.len() { SUNK } else { 0.0 };
            (at - out * sunk, out)
        })
    }));
    let mut sweep = Shaped::default();
    for pair in rows.windows(2) {
        for column in 0..COLUMNS {
            let [a, b] = [pair[0][column], pair[0][column + 1]];
            let [c, d] = [pair[1][column], pair[1][column + 1]];
            for face in [[a, c, d], [a, d, b]] {
                sweep.triangles.push(face.map(|(at, _)| at));
                sweep.normals.push(face.map(|(_, out)| out));
            }
        }
    }
    let mut both = Shaped::default();
    both.add_both(sweep);
    both
}

#[cfg(test)]
mod tests;
