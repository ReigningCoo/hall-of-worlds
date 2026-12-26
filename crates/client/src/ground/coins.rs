//! A heap of coins on the ground (`Load::Coins`, dragons plan PR 4): a low
//! mound strewn with them, most of them gold, a few rolled away from it. The
//! same heap everywhere, turned by where it lies.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};

use super::bag::Model;
use crate::dungeon_map::CELL_SIZE;

/// The mound's radius and height, in world units: six heaps round a dragon
/// meet (`mob::heap_spots`).
const RADIUS: f32 = CELL_SIZE * 0.52;
const HEIGHT: f32 = CELL_SIZE * 0.13;
/// A coin's radius and thickness, much bigger than life so it can be seen.
const COIN: f32 = CELL_SIZE * 0.05;
const THICK: f32 = COIN * 0.3;
/// How many lie on the mound, and how many have rolled away from it.
const ON_MOUND: usize = 110;
const ROLLED: usize = 16;
const COIN_SIDES: usize = 8;
const MOUND_SIDES: usize = 20;
const MOUND_RINGS: usize = 5;

const GOLD: [f32; 3] = [0.86, 0.56, 0.1];
const SILVER: [f32; 3] = [0.62, 0.64, 0.68];
const COPPER: [f32; 3] = [0.6, 0.27, 0.12];

/// How tall a heap is and how far it reaches from its middle, in world units.
pub(super) fn heap_units() -> (f32, f32) {
    (HEIGHT + THICK, RADIUS)
}

/// The mound's height this far out, as a share of its radius.
fn mound(out: f32) -> f32 {
    let left = (1.0 - out * out).max(0.0);
    HEIGHT * left * left.sqrt().max(0.4)
}

/// A number from 0 to 1 for the `n`th of `what`: only looks, so it needn't be
/// the game's own randomness.
fn scatter(n: usize, what: f32) -> f32 {
    ((n as f32 + 1.0) * 12.9898 * what)
        .sin()
        .mul_add(4375.854, 5000.0)
        .fract()
}

/// The heap to draw, and the same with its normals pointing out from each
/// piece, to grow its outlines from.
pub(super) fn heap_models() -> (Model, Model) {
    let mut lit = Model::default();
    let mut outward = Vec::new();
    add_mound(&mut lit);
    outward.extend(lit.normals.iter().copied());
    for n in 0..ON_MOUND + ROLLED {
        let round = scatter(n, 0.618_034) * TAU;
        let out = match n < ON_MOUND {
            // Evenly over the mound.
            true => ((n as f32 + scatter(n, 0.91)) / ON_MOUND as f32).sqrt() * 0.97,
            false => 1.0 + 0.32 * scatter(n, 0.754_878),
        };
        let (sin, cos) = round.sin_cos();
        let slope = (mound(out) - mound(out + 0.02)) / (0.02 * RADIUS);
        let lean = Quat::from_axis_angle(Vec3::new(sin, 0.0, -cos), -slope.min(0.8).atan());
        let tipped = Quat::from_rotation_x(0.5 * (scatter(n, 0.569_840) - 0.5) * out.min(1.0));
        let at = Vec3::new(
            cos * out * RADIUS,
            mound(out) + THICK * 0.5,
            sin * out * RADIUS,
        );
        let metal = match scatter(n, 0.324_718) {
            share if share < 0.62 => GOLD,
            share if share < 0.82 => SILVER,
            _ => COPPER,
        };
        let shade = 0.82 + 0.3 * scatter(n, 0.437_016);
        let colour = metal.map(|part| (part * shade).min(1.0));
        add_coin(&mut lit, &mut outward, (at, lean * tipped), colour);
    }
    lit.uvs = vec![[0.0, 0.0]; lit.positions.len()];
    let for_outline = Model {
        normals: outward,
        ..lit.clone()
    };
    (lit, for_outline)
}

/// The mound under them: darker gold, so gaps between coins look like more.
fn add_mound(model: &mut Model) {
    let row = MOUND_SIDES + 1;
    for ring in 0..=MOUND_RINGS {
        let out = ring as f32 / MOUND_RINGS as f32;
        for side in 0..=MOUND_SIDES {
            let (sin, cos) = ((side % MOUND_SIDES) as f32 / MOUND_SIDES as f32 * TAU).sin_cos();
            let slope = (mound(out) - mound(out + 0.05)) / (0.05 * RADIUS);
            let normal = Vec3::new(cos * slope, 1.0, sin * slope).normalize();
            let place = [cos * out * RADIUS, mound(out), sin * out * RADIUS];
            model.positions.push(place);
            model.normals.push(normal.to_array());
            let [r, g, b] = GOLD.map(|part| part * 0.6);
            model.colours.push([r, g, b, 1.0]);
        }
    }
    for ring in 0..MOUND_RINGS {
        for side in 0..MOUND_SIDES {
            let inner = (ring * row + side) as u32;
            let outer = inner + row as u32;
            (model.indices).extend([inner, inner + 1, outer + 1, inner, outer + 1, outer]);
        }
    }
}

/// A coin lying `at`, turned so: its face and its edge.
fn add_coin(
    model: &mut Model,
    outward: &mut Vec<[f32; 3]>,
    (at, turn): (Vec3, Quat),
    [r, g, b]: [f32; 3],
) {
    let mut put = |point: Vec3, normal: Vec3| {
        model.positions.push((at + turn * point).to_array());
        model.normals.push((turn * normal).to_array());
        model.colours.push([r, g, b, 1.0]);
        outward.push((turn * point.normalize_or(Vec3::Y)).to_array());
        model.positions.len() as u32 - 1
    };
    let rim = |side: usize| {
        let (sin, cos) = (side as f32 / COIN_SIDES as f32 * TAU).sin_cos();
        Vec3::new(cos, 0.0, sin)
    };
    let up = Vec3::Y * THICK * 0.5;
    let middle = put(up, Vec3::Y);
    let face: Vec<u32> = (0..COIN_SIDES)
        .map(|side| put(rim(side) * COIN + up, Vec3::Y))
        .collect();
    let edge: Vec<[u32; 2]> = (0..COIN_SIDES)
        .map(|side| {
            let out = rim(side);
            [put(out * COIN + up, out), put(out * COIN - up, out)]
        })
        .collect();
    for side in 0..COIN_SIDES {
        let next = (side + 1) % COIN_SIDES;
        let ([a, b], [c, d]) = (edge[side], edge[next]);
        (model.indices).extend([middle, face[next], face[side], a, c, d, a, d, b]);
    }
}

#[cfg(test)]
mod tests;
