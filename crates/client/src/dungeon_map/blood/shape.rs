//! The spots as one mesh: each a wobbly round splash of two rings round its
//! middle, with a few small drops beside it, every corner draped on the drawn
//! ground and coloured by how much of its time is left (fresh dark red,
//! drying brown, fading out over its last quarter).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::blood::BloodSpot;
use shared::rng::{Rng, Seed};
use shared::spot::CELL_SPAN;

use super::super::CELL_SIZE;
use crate::common::DrawnGround;

/// Corners round a splash.
const ROUND: usize = 14;

/// Lifted this far over the ground, in cells, so it doesn't flicker with it
/// (as puddles and The Way Inn's mess).
const LIFT: f32 = 0.022;

/// Fresh blood and dried blood (linear).
const FRESH: Vec3 = Vec3::new(0.2, 0.0, 0.005);
const DRIED: Vec3 = Vec3::new(0.07, 0.018, 0.012);

/// The sight mask's ground height for every corner (`sight_mask.wesl`, as
/// plants give it): far above anything, so the mask never takes a spot for a
/// raised top.
const NEVER_RAISED: f32 = 1.0e9;

/// How solid a fresh spot is.
const SOLID: f32 = 0.9;

/// What `spots_mesh` builds into.
#[derive(Default)]
struct Parts {
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// Every spot not faded at `now` (action ticks), as one mesh.
pub(super) fn spots_mesh(spots: &[BloodSpot], ground: &DrawnGround, now: f64) -> Mesh {
    let mut parts = Parts::default();
    for spot in spots {
        let left = (spot.made + spot.lasts) as f64 - now;
        if left <= 0.0 {
            continue;
        }
        let share = (left / spot.lasts.max(1) as f64) as f32;
        let colour = colour_for(share);
        let middle = ground.origin.units((spot.at.x, spot.at.y));
        let radius = f32::from(spot.size) / CELL_SPAN as f32;
        // Its look, from where it lies (merging never moves it).
        let mut rng = Seed::new(Seed::new(0xb100d).at(&[spot.at.x, spot.at.y])).rng();
        splash(&mut parts, ground, (middle, radius), colour, &mut rng);
        for _ in 0..rng.range_u64(1, 5) {
            let turn = rng.range_f64(0.0, std::f64::consts::TAU) as f32;
            let out = radius * rng.range_f64(1.15, 1.7) as f32;
            let drop = middle + Vec2::from_angle(turn) * out;
            let size = radius * rng.range_f64(0.1, 0.22) as f32;
            splash(&mut parts, ground, (drop, size), colour, &mut rng);
        }
    }
    let count = parts.positions.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 1.0, 0.0]; parts.positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, parts.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[NEVER_RAISED, 0.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, parts.colours)
    .with_inserted_indices(Indices::U32(parts.indices))
}

/// A spot's colour with this share of its time left: browner as it dries,
/// fading out over its last quarter.
pub(super) fn colour_for(share: f32) -> [f32; 4] {
    let share = share.clamp(0.0, 1.0);
    let rgb = DRIED.lerp(FRESH, share.powf(0.6));
    let alpha = SOLID * (share / 0.25).min(1.0);
    [rgb.x, rgb.y, rgb.z, alpha]
}

/// One wobbly round at `middle` (cells from the origin), `radius` cells: a
/// middle, a ring halfway out and the edge, each corner on the ground.
fn splash(
    parts: &mut Parts,
    ground: &DrawnGround,
    (middle, radius): (Vec2, f32),
    colour: [f32; 4],
    rng: &mut Rng,
) {
    let first = parts.positions.len() as u32;
    let put = |parts: &mut Parts, at: Vec2| {
        let height = ground.height_at(at.x, at.y) + LIFT;
        parts
            .positions
            .push([at.x * CELL_SIZE, height * CELL_SIZE, at.y * CELL_SIZE]);
        parts.colours.push(colour);
    };
    put(parts, middle);
    let start = rng.range_f64(0.0, 1.0) as f32;
    for corner in 0..ROUND {
        let turn = (corner as f32 + start) / ROUND as f32 * std::f32::consts::TAU;
        let reach = radius * rng.range_f64(0.72, 1.12) as f32;
        let way = Vec2::from_angle(turn);
        put(parts, middle + way * reach * 0.5);
        put(parts, middle + way * reach);
    }
    let ring = ROUND as u32;
    for corner in 0..ring {
        let next = (corner + 1) % ring;
        let (inner, outer) = (first + 1 + corner * 2, first + 2 + corner * 2);
        let (next_inner, next_outer) = (first + 1 + next * 2, first + 2 + next * 2);
        parts.indices.extend_from_slice(&[first, next_inner, inner]);
        parts
            .indices
            .extend_from_slice(&[inner, next_inner, outer, outer, next_inner, next_outer]);
    }
}

#[cfg(test)]
mod tests;
