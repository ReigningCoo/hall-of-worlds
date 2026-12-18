//! Tack drawn on a beast's model (companions' home plan PR 9, `shared::tack`):
//! a collar round the base of its neck with a pouch under it, a girth round
//! its middle with a pouch either side, or a saddle over its back with a
//! girth and saddlebags behind. Built over the trunk's rings, so it fits any
//! beast it may go on; in millimetres, as the body is.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use shared::body::{Layout, RINGS, Ring};
use shared::material::Material;
use shared::tack::{Tack, TackForm};

use super::trunk::{Axes, middle_of, ring_at};
use super::{ROUND, Triangle, loft};

/// Tack's leather colour, by its leather.
pub(in crate::item_art) fn tack_colour(form: &TackForm) -> [u8; 3] {
    match form.leather {
        Material::BuffLeather => [196, 168, 116],
        Material::Suede => [150, 112, 80],
        _ => [112, 70, 38],
    }
}

/// The triangles of `form` on a beast of `layout`; none on an upright body.
pub(in crate::item_art) fn tack_on(layout: &Layout, form: &TackForm) -> Vec<Triangle> {
    let mut triangles = Vec::new();
    if layout.frame().is_some() {
        return triangles;
    }
    let axes = Axes::of(layout);
    let rings = &layout.spine.rings;
    let (first, last) = (rings[0].along as f32, rings[RINGS - 1].along as f32);
    let at = |share: f32| ring_at(rings, first + (last - first) * share);
    match form.tack {
        Tack::Collar => {
            let neck = rings[RINGS - 1];
            band(&mut triangles, &axes, &neck, (12.0, 4.0));
            let below = middle_of(&axes, &neck) + axes.front * (neck.belly as f32 + 20.0);
            let size = neck.half as f32 * 0.35;
            bag(&mut triangles, below, Vec3::new(size, size, size * 0.6));
        }
        Tack::Belt => {
            let middle = at(0.55);
            band(&mut triangles, &axes, &middle, (25.0, 4.0));
            side_bags(&mut triangles, &axes, &middle, 0.45);
        }
        Tack::Saddle => {
            let (girth, behind) = (at(0.62), at(0.4));
            band(&mut triangles, &axes, &girth, (20.0, 4.0));
            seat(&mut triangles, &axes, (at(0.48), at(0.75)));
            side_bags(&mut triangles, &axes, &behind, 0.7);
        }
    }
    triangles
}

/// The point `out` millimetres outside `ring`'s outline, `angle` round from
/// the left through the belly (a quarter turn) and over the back (three).
fn outside(axes: &Axes, ring: &Ring, angle: f32, out: f32) -> Vec3 {
    let (across, deep) = (
        ring.half as f32 + out,
        (ring.belly + ring.back) as f32 / 2.0 + out,
    );
    middle_of(axes, ring) + Vec3::X * across * angle.cos() + axes.front * deep * angle.sin()
}

/// A strap all round `ring`, `(wide, out)`: this wide along the spine, so
/// far off the skin.
fn band(triangles: &mut Vec<Triangle>, axes: &Axes, ring: &Ring, (wide, out): (f32, f32)) {
    let round = |shift: f32| -> Vec<Vec3> {
        (0..ROUND)
            .map(|at| outside(axes, ring, at as f32 / ROUND as f32 * TAU, out) + axes.along * shift)
            .collect()
    };
    loft(triangles, &[round(-wide / 2.0), round(wide / 2.0)]);
}

/// The saddle's seat over the back from `ring`s `(front, back)`, raised at
/// both ends (pommel and cantle).
fn seat(triangles: &mut Vec<Triangle>, axes: &Axes, (front, back): (Ring, Ring)) {
    const ARC: usize = 6;
    let section = |ring: &Ring, high: f32| -> Vec<Vec3> {
        let angle = |at: usize| PI + 0.35 + (PI - 0.7) * at as f32 / (ARC - 1) as f32;
        let over = (0..ARC).map(|at| outside(axes, ring, angle(at), high));
        let under = (0..ARC).rev().map(|at| outside(axes, ring, angle(at), 4.0));
        over.chain(under).collect()
    };
    let rise = front.half as f32 * 0.3;
    let rings = [
        (front, rise * 1.4),
        (front, rise),
        (back, rise),
        (back, rise * 1.6),
    ];
    let nudge = [8.0, -30.0, 30.0, -8.0];
    let stations: Vec<Vec<Vec3>> = (rings.iter().zip(nudge))
        .map(|((ring, high), nudge)| {
            let points = section(ring, *high);
            points
                .into_iter()
                .map(|point| point + axes.along * nudge)
                .collect()
        })
        .collect();
    loft(triangles, &stations);
}

/// A bag hanging either side of `ring`, `share` of its depth tall.
fn side_bags(triangles: &mut Vec<Triangle>, axes: &Axes, ring: &Ring, share: f32) {
    let deep = (ring.belly + ring.back) as f32 / 2.0;
    let size = Vec3::new(
        ring.half as f32 * 0.22,
        deep * share / 2.0,
        deep * share * 0.4,
    );
    for side in [0.0, PI] {
        let at = outside(axes, ring, side, size.x) + axes.front * deep * 0.1;
        bag(triangles, at, size);
    }
}

/// A box of half sizes `size` (across, down, along) about `at`.
fn bag(triangles: &mut Vec<Triangle>, at: Vec3, size: Vec3) {
    let face = |y: f32| -> Vec<Vec3> {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|(x, z)| at + Vec3::new(x * size.x, y, z * size.z))
            .collect()
    };
    loft(triangles, &[face(-size.y), face(size.y)]);
}
