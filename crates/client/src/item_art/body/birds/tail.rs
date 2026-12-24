//! A bird's tail (`shared::body::Tail`): a few broad feathers over one another trailing
//! from the rump, spread a little; a turkey cock's, as long as his back, in an upright
//! fan; and a cock's sickles, arching up and falling behind him.

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::{Layout, Tail};

use super::super::trunk::Axes;
use super::super::{Shaped, skin};
use super::kinds::Kind;
use super::sheet::{BELOW, Point, Sheet};
use super::wing::EVEN;

/// Feathers in a trailing tail and in an upright fan.
const TRAILING: usize = 7;
const FANNED: usize = 13;
/// Each sickle: how far across it is, in its widths, and its length as a share.
const SICKLES: [(f32, f32); 7] = [
    (-2.2, 0.55),
    (-1.5, 0.8),
    (-0.7, 0.95),
    (0.0, 1.0),
    (0.7, 0.95),
    (1.5, 0.8),
    (2.2, 0.55),
];
/// The way an upright fan stands, near enough as long as one.
const UPRIGHT: Vec3 = Vec3::new(0.0, 0.917, -0.399);

pub(super) fn build(feathers: &mut Shaped, layout: &Layout) {
    let long = layout.parts.tail as f32;
    match layout.parts.tail_shape {
        Tail::Sickle => sickles(feathers, layout, long),
        _ if is_display(layout) => fan(feathers, layout, long),
        _ => trailing(feathers, layout, long),
    }
}

/// Whether a tail is held up in a fan: as long as the back, near enough.
fn is_display(layout: &Layout) -> bool {
    layout.parts.tail * 10 > layout.spine.neck_base * 8
}

/// Where a tail grows from, within the rump, and the way it points.
pub(in crate::item_art::body) fn root(layout: &Layout) -> (Vec3, Vec3) {
    let axes = Axes::of(layout);
    let deep = layout.spine.chest.half.1 as f32;
    let at = axes.at(layout.spine.neck_base as f32 * -0.74 * skin::behind(layout))
        - axes.front * deep * 0.3;
    if is_display(layout) && layout.parts.tail_shape == Tail::Fan {
        return (at, UPRIGHT);
    }
    // On along the back, but nearer level; a comb is a fowl's, which holds it up.
    let level = if layout.parts.comb > 0 { 0.75 } else { 0.12 };
    let way = -axes.along * 0.75 + Vec3::new(0.0, level, -0.5);
    let mut way = way.normalize_or(Vec3::NEG_Z);
    // Clear of the ground.
    let long = layout.parts.tail as f32 * 1.4 + deep * 0.3;
    way.y = way.y.max(-(at.y * 0.8 / long.max(1.0)));
    (at, way.normalize_or(Vec3::NEG_Z))
}

/// Where its bones run (`tail::tail_path`): straight on from the rump to its tip.
pub(in crate::item_art::body) fn path(layout: &Layout, long: f32) -> [(Vec3, f32); 4] {
    let (at, way) = root(layout);
    [0.0, 0.33, 0.66, 1.0].map(|share| (at + way * long * share, 6.0))
}

fn trailing(feathers: &mut Shaped, layout: &Layout, long: f32) {
    let (at, way) = root(layout);
    // From within the rump, which the length is past.
    let tail = &Kind::of(layout).tail;
    let long = long * tail.long + layout.spine.neck_base as f32 * 0.16;
    let wide = (layout.spine.chest.half.0 as f32 * tail.wide).min(long * 0.3);
    let out = Vec3::X.cross(way).normalize_or(Vec3::Y);
    let out = out * out.y.signum();
    let columns = (0..=TRAILING * 2)
        .map(|half| {
            let across = half as f32 / TRAILING as f32 - 1.0;
            let short = if half % 2 == 1 { 1.0 } else { 0.95 };
            let end = long * short * (1.0 - tail.wedge * across.abs().powf(1.4));
            let (sin, cos) = (across * tail.spread).sin_cos();
            let ray = way * cos + Vec3::X * sin;
            // Roofed: its middle feathers highest.
            let sink = across * across * wide * 0.4;
            [0.0, 0.55, 0.86, 1.0]
                .map(|share| Point {
                    at: at + Vec3::X * across * wide + ray * end * share - out * sink,
                    out: (out + Vec3::X * across * 0.5).normalize(),
                    share: None,
                })
                .to_vec()
        })
        .collect();
    let even = Kind::of(layout).wing.even;
    let shade = |column: usize, row: usize| match even {
        true => EVEN[column / 2 % 2],
        false => tail.light[row] - [0, 12][column / 2 % 2],
    };
    Sheet(columns).add(feathers, wide * 0.12, (&[0, 1, 3], BELOW), shade);
}

/// A half circle of feathers leaning a little back.
fn fan(feathers: &mut Shaped, layout: &Layout, long: f32) {
    let (at, _) = root(layout);
    let up = UPRIGHT.normalize();
    let out = Vec3::new(0.0, 0.4, 0.92).normalize();
    let columns = (0..=FANNED * 2)
        .map(|half| {
            let angle = (half as f32 / (FANNED * 2) as f32 - 0.5) * PI * 0.95;
            let ray = Vec3::X * angle.sin() + up * angle.cos();
            let short = if half % 2 == 1 { 1.0 } else { 0.93 };
            // Dished forwards towards its edge.
            [0.08, 0.5, 0.86, 1.0]
                .map(|share: f32| Point {
                    at: at + (ray * share * short + out * share * share * 0.1) * long,
                    out,
                    share: None,
                })
                .to_vec()
        })
        .collect();
    let shade = |column: usize, row: usize| [206, 124, 255][row] - [0, 14][column / 2 % 2];
    Sheet(columns).add(feathers, long * 0.02, (&[0, 1, 3], BELOW), shade);
}

/// Long narrow feathers up and back, over the top and down past where they began.
fn sickles(feathers: &mut Shaped, layout: &Layout, long: f32) {
    let (root, _) = root(layout);
    let wide = long * 0.075;
    for (at, (across, share)) in SICKLES.into_iter().enumerate() {
        let long = long * share;
        let run = |t: f32| {
            root + Vec3::new(
                across * wide * (0.35 + t * 0.9),
                long * (0.62 * (t * PI * 0.9).sin() - 0.18 * t),
                -long * 0.8 * t,
            )
        };
        let columns: Vec<Vec<Point>> = (0..=8)
            .map(|step| {
                let t = step as f32 / 8.0;
                let along = (run((t + 0.04).min(1.0)) - run((t - 0.04).max(0.0))).normalize();
                let up = Vec3::X.cross(along).normalize_or(Vec3::Y);
                let half = wide * (1.0 - t * t) * 0.62 + wide * 0.06;
                let out = Vec3::X * if across < 0.0 { -1.0 } else { 1.0 };
                [-1.0, 0.0, 1.0]
                    .map(|side: f32| Point {
                        at: run(t) + up * half * side + out * wide * 0.12 * (1.0 - side.abs()),
                        out,
                        share: None,
                    })
                    .to_vec()
            })
            .collect();
        let light = [255, 226][at % 2];
        Sheet(columns).add(feathers, wide * 0.24, (&[0, 1, 2], BELOW), |_, _| light);
    }
}
