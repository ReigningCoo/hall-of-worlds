//! What is drawn on a surface rather than standing off it: rows of rings, quilting,
//! seams. Only their outer faces, with as many points as the surface under them has, so
//! none sinks into it.

use std::f32::consts::TAU;

use super::surface::{ROUND, Surface};
use super::{Model, Stuff, face};
use crate::item_art::body::Triangle;

/// How far in front of the surface they lie, beyond what is asked.
const PROUD: f32 = 1.1;
/// From one row of rings to the next, about, in millimetres.
const RING_ROW: f32 = 15.0;
/// Rows of points down a seam.
const SEAM_ROWS: usize = 14;

/// How many columns of points a surface needs from side to side to look round: as many
/// as cloth round the trunk has, for the share of a turn it goes.
pub(super) fn columns_round(surface: Surface) -> usize {
    const TRIED: usize = 12;
    let turned = |v: f32| -> f32 {
        (0..TRIED)
            .map(|at| {
                let out = |at: usize| surface(at as f32 / TRIED as f32, v).1;
                out(at).angle_between(out(at + 1))
            })
            .sum()
    };
    let turned = turned(0.02).max(turned(0.5));
    ((turned / TAU * ROUND as f32).ceil() as usize).clamp(4, ROUND)
}

/// The outer face of part of a surface, `lift` off it.
fn mark(
    triangles: &mut Vec<Triangle>,
    surface: Surface,
    (u0, u1): (f32, f32),
    (v0, v1): (f32, f32),
    (rows, columns): (usize, usize),
    lift: f32,
) {
    let at = |row: usize, column: usize| {
        let u = u0 + (u1 - u0) * column as f32 / columns as f32;
        let v = v0 + (v1 - v0) * row as f32 / rows as f32;
        let (point, out) = surface(u, v);
        (point + out * (lift + PROUD), out)
    };
    for row in 0..rows {
        for column in 0..columns {
            let [(a, out), (b, _)] = [at(row, column), at(row, column + 1)];
            let [(d, _), (c, _)] = [at(row + 1, column), at(row + 1, column + 1)];
            face(triangles, a, b, c, out);
            face(triangles, a, c, d, out);
        }
    }
}

/// Thin darker lines across a surface: rows of rings sewn on, or quilting.
pub(in crate::item_art) fn lines(model: &mut Model, surface: Surface, count: usize, lift: f32) {
    let half = 0.012_f32.min(0.3 / count as f32);
    let size = (1, columns_round(surface));
    for line in 1..count {
        let v = line as f32 / count as f32;
        let rows = (v - half, v + half);
        let shade = model.of(Stuff::Shade);
        mark(shade, surface, (0.0, 1.0), rows, size, lift);
    }
}

/// Rows of rings over mail `long` millimetres down, drawn as shade between them, with
/// one at each end so mail that goes on from it carries on evenly.
pub(super) fn rings(triangles: &mut Vec<Triangle>, surface: Surface, long: f32) {
    let count = (long / RING_ROW).round().max(2.0) as usize;
    let half = 0.25 / count as f32;
    let size = (1, columns_round(surface));
    for line in 0..count {
        let v = (line as f32 + 0.5) / count as f32;
        let rows = (v - half, v + half);
        mark(triangles, surface, (0.0, 1.0), rows, size, 2.4);
    }
}

/// A seam or opening all the way down a surface, `u` of the way across it.
pub(super) fn seam(triangles: &mut Vec<Triangle>, surface: Surface, u: f32, wide: f32, lift: f32) {
    let across = (u - wide / 2.0, u + wide / 2.0);
    mark(triangles, surface, across, (0.0, 1.0), (SEAM_ROWS, 1), lift);
}
