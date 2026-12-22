//! An animal's mane, laid over its skin: thickest along the crest of the neck and
//! thinning to a ragged edge down each side, further round the longer it is, to a ruff
//! all but round a lion's neck. A horse's falls between its ears as well.

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::{HeadShape, Layout, Toes};

use super::super::neck_curve::NeckCurve;
use super::super::{HeadAxes, Skin, Triangle, crown, fringe};

/// Lengths along the neck.
const STEPS: usize = 7;
/// How far round the neck one strip goes, about, in radians.
const STRIP: f32 = 0.62;
/// How far round a mane may reach from the crest: nearly to the throat.
const ROUND: f32 = 2.75;
/// How thick it is at the crest: this share of how long it hangs, but no more than this
/// share of the neck's radius.
const THICK: (f32, f32) = (0.3, 0.4);
/// How thick it is at least, as a share of how far out the skin is: its strips are flat
/// where the neck is round.
const LEAST: f32 = 0.07;

/// Along the top of the neck from the withers to behind the ears.
pub(super) fn build(
    triangles: &mut Vec<Triangle>,
    layout: &Layout,
    shape: &HeadShape,
    skin: &Skin,
) {
    let hang = layout.parts.mane as f32;
    let radius = (layout.neck.radius as f32).max(1.0);
    let axes = HeadAxes::of(layout, shape);
    let skull = crown(shape);
    // Inside the neck, from its root to the middle of the skull under the ears.
    let curve = NeckCurve::of(layout);
    let poll = axes.at(skull.along as f32 * 0.6, skull.back as f32 * 0.2, 0.0);
    let along = (poll - curve.root).normalize_or(Vec3::Y);
    let straight = (Vec3::Y - along * Vec3::Y.dot(along)).normalize_or(Vec3::NEG_Z);
    let round = (hang / radius * 1.15).clamp(0.5, ROUND);
    // A short one narrows to the poll; a ruff frames the face.
    let ends = if round < 2.0 { 0.42 } else { 0.6 };
    let strips = (round / STRIP).ceil().max(2.0) as usize;
    let thick = (hang * THICK.0).min(radius * THICK.1);
    let rows: Vec<Vec<Vec3>> = (0..=STEPS)
        .map(|step| {
            let t = step as f32 / STEPS as f32;
            let middle = curve.at(t).lerp(poll, t * t);
            let crest = match curve.bends() {
                true => -curve.under(t),
                // A horse's comes up between its ears.
                false if layout.parts.toes == Toes::One => {
                    straight.lerp(Vec3::Y, t * t).normalize()
                }
                false => straight,
            };
            // Longest in the middle of the neck, and ragged: every other lock shorter.
            let full = ends + (1.0 - ends) * (t * PI).sin();
            let ragged = if step % 2 == 0 { 1.0 } else { 0.84 };
            let reach = round * full * if step == 0 { 0.4 } else { ragged };
            // Rising out of the coat at the withers.
            let rise = (t * 3.0).min(1.0);
            (0..=2 * strips)
                .map(|at| {
                    let across = at as f32 / strips as f32 - 1.0;
                    let (sin, cos) = (across * reach).sin_cos();
                    let way = crest * cos + Vec3::X * sin;
                    let on = skin.leaves(middle, way, radius * 4.0);
                    // Fullest at the crest, and into the skin at its edge.
                    let lift = match across.abs() {
                        edge if edge > 0.99 || step == 0 => -radius * 0.03,
                        side => thick * full * rise * (1.0 - side * side) + on.max(radius) * LEAST,
                    };
                    middle + way * (on + lift)
                })
                .collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for at in 0..2 * strips {
            let (a, b, c, d) = (pair[0][at], pair[0][at + 1], pair[1][at + 1], pair[1][at]);
            triangles.extend([[a, d, c], [a, c, b]]);
        }
    }
    cap(triangles, &rows[STEPS], poll);
    if layout.parts.toes == Toes::One {
        fringe::forelock(triangles, layout, shape);
    }
}

/// Closes the end behind the ears.
fn cap(triangles: &mut Vec<Triangle>, last: &[Vec3], poll: Vec3) {
    let middle = poll.lerp(last[last.len() / 2], 0.5);
    triangles.extend(last.windows(2).map(|pair| [middle, pair[1], pair[0]]));
}
