//! Bare red skin on a bird's measured head, drawn apart from its feathers in its own
//! colour: a comb along the top of the skull, wattles hanging under the beak, a
//! turkey's snood hanging from the forehead over its beak, and caruncles, knobbly
//! lumps over the face and round the beak's base.

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::{HEAD_RINGS, HeadShape, Layout, Side};

use super::{HeadAxes, Triangle, birds, blob, limb};

/// The bare skin this layout's head has, if any.
pub(in crate::item_art) fn flesh(layout: &Layout) -> Vec<Triangle> {
    let mut triangles = Vec::new();
    let Some(shape) = birds::head_shape(layout) else {
        return triangles;
    };
    let axes = HeadAxes::of(layout, &shape);
    let parts = layout.parts;
    if parts.comb > 0 && !birds::has_casque(layout) {
        comb(&mut triangles, parts.comb as f32, &shape, &axes);
    }
    if parts.wattles > 0 {
        wattles(&mut triangles, parts.wattles as f32, &shape, &axes);
    }
    if parts.snood > 0 {
        snood(&mut triangles, parts.snood as f32, &shape, &axes);
    }
    if parts.caruncles > 0 {
        caruncles(&mut triangles, parts.caruncles as f32, &shape, &axes);
    }
    triangles
}

/// A comb's points: how far back along it each is and how high it stands, and how high
/// the dip after it.
const POINTS: [(f32, f32, f32); 5] = [
    (0.06, 0.55, 0.42),
    (0.28, 0.85, 0.5),
    (0.5, 1.0, 0.55),
    (0.74, 0.92, 0.52),
    (1.02, 0.7, 0.0),
];

/// A single blade along the top of the skull from the beak back, cut into points.
fn comb(triangles: &mut Vec<Triangle>, tall: f32, shape: &HeadShape, axes: &HeadAxes) {
    let (front, back) = (&shape.rings[4], &shape.rings[2]);
    let (front, back) = (
        Vec2::new(front.along as f32 + tall * 0.3, front.back as f32),
        Vec2::new(back.along as f32 - tall * 0.65, back.back as f32 * 0.94),
    );
    let on = |along: f32, up: f32, across: f32| {
        // Over the skull's curve, sunk a little into it.
        let foot = front.lerp(back, along) + Vec2::Y * (0.5 - (along - 0.5).abs()) * tall * 0.1;
        axes.at(foot.x, foot.y - tall * 0.12 + up * tall, across)
    };
    let thick = (tall * 0.1).max(1.5);
    let mut edge = vec![(0.0, 0.0)];
    for (at, (along, high, dip)) in POINTS.into_iter().enumerate() {
        edge.push((along, high));
        let next = POINTS.get(at + 1).map_or(1.0, |next| next.0);
        edge.push(((along + next) / 2.0, dip));
    }
    for pair in edge.windows(2) {
        let [(a, high), (b, higher)] = [pair[0], pair[1]];
        for side in [1.0, -1.0] {
            let quad = [
                on(a.min(1.0), 0.0, side * thick),
                on(b.min(1.0), 0.0, side * thick),
                on(b, higher, side * thick * 0.35),
                on(a, high, side * thick * 0.35),
            ];
            let mut faces = [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]];
            for face in &mut faces {
                if (face[1] - face[0]).cross(face[2] - face[0]).x * side < 0.0 {
                    face.swap(1, 2);
                }
            }
            triangles.extend(faces);
        }
        let [a, b] = [(a, high), (b, higher)]
            .map(|(along, up)| [1.0, -1.0].map(|side| on(along, up, side * thick * 0.35)));
        triangles.extend([[a[0], b[0], b[1]], [a[0], b[1], a[1]]]);
    }
}

/// Two wattles hanging under the beak.
fn wattles(triangles: &mut Vec<Triangle>, long: f32, shape: &HeadShape, axes: &HeadAxes) {
    let under = shape.rings[HEAD_RINGS - 3];
    for side in Side::BOTH {
        let across = side.sign() as f32 * under.half as f32 * 0.4;
        let hang = axes.at(
            under.along as f32,
            -(under.belly as f32) - long * 0.3,
            across,
        );
        blob(
            triangles,
            hang,
            Vec3::new(3.0, long * 0.35 * (PI / 4.0), long * 0.2),
        );
    }
}

/// From the forehead above the beak's base, forwards over it and hanging down one
/// side of it.
fn snood(triangles: &mut Vec<Triangle>, long: f32, shape: &HeadShape, axes: &HeadAxes) {
    let brow = shape.rings[HEAD_RINGS - 3];
    let nose = shape.rings[HEAD_RINGS - 1];
    let root = axes.at(brow.along as f32, brow.back as f32, 0.0);
    let over = axes.at(
        nose.along as f32,
        nose.back as f32 + long * 0.1,
        long * 0.08,
    );
    let tip = over + Vec3::new(long * 0.12, -long * 0.75, long * 0.08);
    limb(
        triangles,
        &[
            (root, long * 0.07),
            (over, long * 0.08),
            (over.lerp(tip, 0.5), long * 0.09),
            (tip, long * 0.06),
        ],
    );
}

/// Knobbly lumps over the face's sides and round the beak's base.
fn caruncles(triangles: &mut Vec<Triangle>, thick: f32, shape: &HeadShape, axes: &HeadAxes) {
    for ring in &shape.rings[HEAD_RINGS / 2..HEAD_RINGS - 1] {
        let mid = (ring.back - ring.belly) as f32 / 2.0;
        let deep = (ring.belly + ring.back) as f32 / 2.0;
        for side in Side::BOTH {
            let out = side.sign() as f32;
            for up in [-0.4, 0.3] {
                let at = axes.at(
                    ring.along as f32,
                    mid + deep * up,
                    out * ring.half as f32 * 0.9,
                );
                blob(triangles, at, Vec3::splat(thick));
            }
        }
    }
}
