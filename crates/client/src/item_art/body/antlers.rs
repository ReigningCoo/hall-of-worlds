//! Antlers (`shared::body::Parts::antlers`) on a measured head: from the top of the
//! skull each a beam sweeping up and back, then forwards at the top, with its tines
//! (`Parts::tines`) spread along it pointing forwards and up, and a brow tine over the
//! face when it has any.

use bevy::prelude::*;
use shared::body::{HeadShape, Layout, Side};

use super::{HeadAxes, Triangle, crown, limb};

/// The beam's bends, as shares of its length: out to its side, up, and forwards.
const BEAM: [Vec3; 5] = [
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(0.2, 0.35, -0.25),
    Vec3::new(0.35, 0.7, -0.32),
    Vec3::new(0.42, 0.95, -0.12),
    Vec3::new(0.4, 1.05, 0.1),
];

/// A stag's, swept back and never forwards.
const SWEPT: [Vec3; 5] = [
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(0.2, 0.2, -0.36),
    Vec3::new(0.38, 0.42, -0.66),
    Vec3::new(0.44, 0.7, -0.84),
    Vec3::new(0.36, 0.96, -0.9),
];

/// The antlers, if the head has any.
pub(super) fn build(
    triangles: &mut Vec<Triangle>,
    layout: &Layout,
    shape: &HeadShape,
    axes: &HeadAxes,
) {
    for path in paths(layout, shape, axes) {
        limb(triangles, &path);
    }
}

/// Where each beam and tine runs and how thick it is, each beam before its tines.
pub(super) fn paths(layout: &Layout, shape: &HeadShape, axes: &HeadAxes) -> Vec<Vec<(Vec3, f32)>> {
    let mut paths = Vec::new();
    let length = layout.parts.antlers as f32;
    if length <= 0.0 {
        return paths;
    }
    let skull = crown(shape);
    let (along, top, half) = (skull.along as f32, skull.back as f32, skull.half as f32);
    let thick = (length * 0.045).max(5.0);
    // A reindeer has no mane, only its ruff.
    let stag = layout.parts.mane > 0;
    let beam_of = if stag { &SWEPT } else { &BEAM };
    let tines = layout.parts.tines.clamp(0, 8) as usize;
    for side in Side::BOTH {
        let out = side.sign() as f32;
        let place = |share: Vec3| {
            axes.at(
                along + share.z * length,
                top * 0.9 + share.y * length,
                out * (half * 0.5 + share.x * length),
            )
        };
        let beam: Vec<(Vec3, f32)> = beam_of
            .iter()
            .enumerate()
            .map(|(at, &share)| {
                let t = at as f32 / (BEAM.len() - 1) as f32;
                (place(share), thick * (1.0 - 0.7 * t))
            })
            .collect();
        paths.push(beam);
        for tine in 0..tines {
            // The first low over the brow, the rest spread up the beam.
            let t = if tine == 0 {
                0.12
            } else {
                0.35 + 0.55 * tine as f32 / tines as f32
            };
            // A stag's tines turn up as they reach forwards.
            let way = match stag {
                true => (forwards(axes) + Vec3::Y * 0.7).normalize(),
                false => forwards(axes),
            };
            let share = along_beam(beam_of, t);
            let (root, long) = (place(share), length * if tine == 0 { 0.3 } else { 0.22 });
            let tip = place(share + Vec3::new(0.04, 0.12, 0.0)) + way * long;
            let middle = root.lerp(tip, 0.5) + Vec3::Y * long * 0.12;
            paths.push(vec![
                (root, thick * 0.55),
                (middle, thick * 0.4),
                (tip, 2.0),
            ]);
        }
    }
    paths
}

/// The point this share of the way along the beam, as shares of its length.
fn along_beam(beam: &[Vec3; 5], t: f32) -> Vec3 {
    let scaled = t.clamp(0.0, 1.0) * (BEAM.len() - 1) as f32;
    let at = (scaled as usize).min(BEAM.len() - 2);
    beam[at].lerp(beam[at + 1], scaled - at as f32)
}

/// The head's forwards, level.
fn forwards(axes: &HeadAxes) -> Vec3 {
    let ahead = axes.at(1.0, 0.0, 0.0) - axes.at(0.0, 0.0, 0.0);
    Vec3::new(0.0, ahead.y.max(0.0) * 0.3, ahead.z).normalize_or(Vec3::Z)
}
