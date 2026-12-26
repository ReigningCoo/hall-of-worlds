//! Horns, antlers and tusks on an animal's head: along the same paths as on any other
//! (`horns.rs`, `antlers.rs`, `mouth.rs`), curved instead of bent, from inside the
//! skull, in their own colours.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{HeadShape, Layout};

use super::super::{Shaped, Triangle, antlers, horns, mouth};
use super::{HeadAxes, crown};

/// Colours at the root and at the tip.
pub(in crate::item_art::body) type Colours = [[u8; 3]; 2];
const HORN: Colours = [[146, 128, 100], [58, 48, 40]];
const ANTLER: Colours = [[122, 94, 66], [186, 164, 130]];
const TUSK: Colours = [[226, 214, 188]; 2];

/// Lengths of a horn between its bends.
const CURVE: usize = 3;
/// How thick a horn is, as a share of the sawn-off ones other bodies have.
const SLIM: f32 = 0.8;

pub(super) fn build(details: &mut Shaped, layout: &Layout, shape: &HeadShape) {
    build_in(details, layout, shape, HORN);
}

/// The same with horns of these colours, at the root and at the tip.
pub(in crate::item_art::body) fn build_in(
    details: &mut Shaped,
    layout: &Layout,
    shape: &HeadShape,
    horn: Colours,
) {
    let axes = HeadAxes::of(layout, shape);
    let skull = crown(shape);
    let inside = axes.at(skull.along as f32, 0.0, 0.0);
    for path in horns::paths(layout, shape, &axes) {
        // A ram's coil has bends enough.
        let steps = if path.len() > 4 { 1 } else { CURVE };
        let slim = path.iter().map(|(at, thick)| (*at, thick * SLIM));
        let path = curved(&slim.collect::<Vec<_>>(), steps);
        tube(details, &rooted(path, inside), 7, horn);
    }
    for path in antlers::paths(layout, shape, &axes) {
        tube(details, &rooted(path, inside), 5, ANTLER);
    }
    if layout.parts.tusks > 0 {
        for path in mouth::tusk_paths(layout.parts.tusks as f32, shape, &axes) {
            tube(details, &path, 5, TUSK);
        }
    }
}

/// One short horn, from inside what it stands on (`root`) to its tip.
pub(in crate::item_art::body) fn spike(
    details: &mut Shaped,
    [root, tip]: [Vec3; 2],
    thick: f32,
    horn: Colours,
) {
    let path = [
        (root, thick),
        (root.lerp(tip, 0.55), thick * 0.62),
        (tip, 1.5),
    ];
    tube(details, &path, 5, horn);
}

/// The same path begun halfway to this point, so its open end is inside what it stands
/// on; a tine's own beam is nearer.
fn rooted(mut path: Vec<(Vec3, f32)>, inside: Vec3) -> Vec<(Vec3, f32)> {
    let (root, thick) = path[0];
    let way = (inside - root).clamp_length_max(thick * 2.0) * 0.7;
    path.insert(0, (root + way, thick * 0.8));
    path
}

/// A path through the same points turning gradually, `steps` lengths from each to the
/// next.
fn curved(path: &[(Vec3, f32)], steps: usize) -> Vec<(Vec3, f32)> {
    let last = path.len() - 1;
    let mut curve = vec![path[0]];
    for at in 0..last {
        let ((a, from), (b, to)) = (path[at], path[at + 1]);
        let (before, after) = (path[at.saturating_sub(1)].0, path[(at + 2).min(last)].0);
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            // Leaving and arriving by the way from the point before to the one after.
            let (leaving, arriving) = ((b - before) / 2.0, (after - a) / 2.0);
            let blend = t * t * (3.0 - 2.0 * t);
            let place = a.lerp(b, blend) + leaving * (t * (1.0 - t) * (1.0 - t))
                - arriving * (t * t * (1.0 - t));
            curve.push((place, from + (to - from) * t));
        }
    }
    curve
}

/// A smooth tube along a path, open at its root, from one colour to the other.
fn tube(details: &mut Shaped, path: &[(Vec3, f32)], points: usize, [from, to]: Colours) {
    let last = path.len() - 1;
    // Outwards on both sides, so they mirror each other.
    let mut across = Vec3::X * path[last / 2].0.x.signum();
    let ring = |at: usize| -> Vec<Vec3> {
        let (place, thick) = path[at];
        let on = path[(at + 1).min(last)].0 - path[at.saturating_sub(1)].0;
        let along = on.normalize_or(Vec3::Y);
        // Carried on from the ring before, so the tube doesn't twist.
        across = (across - along * across.dot(along)).normalize_or(Vec3::Z);
        let other = along.cross(across);
        let turn = |point: usize| Vec2::from_angle(point as f32 / points as f32 * TAU);
        (0..points)
            .map(|point| place + (across * turn(point).x + other * turn(point).y) * thick)
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = (0..=last).map(ring).collect();
    let mut tube: Vec<Triangle> = Vec::new();
    for pair in rings.windows(2) {
        for at in 0..points {
            let next = (at + 1) % points;
            let (a, b, c, d) = (pair[0][at], pair[0][next], pair[1][next], pair[1][at]);
            tube.extend([[a, b, c], [a, c, d]]);
        }
    }
    let count = tube.len();
    details.add_smooth(tube);
    for at in 0..count {
        // Changing mostly towards the tip.
        let t = ((at / (2 * points)) as f32 / last as f32).powi(2);
        let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t) as u8;
        let colour = std::array::from_fn(|way| mix(from[way], to[way]));
        details.colours.push(colour);
    }
}
