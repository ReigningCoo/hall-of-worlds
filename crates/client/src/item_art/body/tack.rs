//! Tack drawn on a beast's model (companions' home plan PR 9, `shared::tack`):
//! a collar round the base of its neck with a pouch under it, a girth round
//! its middle with a pouch either side, or a saddle over its back with a
//! girth and saddlebags behind. Built over the trunk's rings, so it fits any
//! beast it may go on, and moved out to clear the skin of an animal drawn as
//! one, which muscles and the neck make fuller than its rings; in millimetres,
//! as the body is.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use shared::body::{Layout, RINGS, Ring};
use shared::material::Material;
use shared::tack::{Tack, TackForm};

use super::skin::Skin;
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
    let fit = Fit {
        axes: Axes::of(layout),
        skin: Skin::of(layout),
    };
    let rings = &layout.spine.rings;
    let (first, last) = (rings[0].along as f32, rings[RINGS - 1].along as f32);
    let at = |share: f32| ring_at(rings, first + (last - first) * share);
    match form.tack {
        Tack::Collar => {
            let neck = rings[RINGS - 1];
            band(&mut triangles, &fit, &neck, (12.0, STRAP));
            let below = fit.outside(&neck, TAU / 4.0, 20.0, 0.0);
            let size = neck.half as f32 * 0.35;
            bag(&mut triangles, below, Vec3::new(size, size, size * 0.6));
        }
        Tack::Belt => {
            let middle = at(0.55);
            band(&mut triangles, &fit, &middle, (25.0, STRAP));
            side_bags(&mut triangles, &fit, &middle, 0.45);
        }
        Tack::Saddle => {
            let (girth, behind) = (at(0.62), at(0.4));
            band(&mut triangles, &fit, &girth, (20.0, STRAP));
            seat(&mut triangles, &fit, (at(0.48), at(0.75)));
            side_bags(&mut triangles, &fit, &behind, 0.7);
        }
    }
    triangles
}

/// How far off the skin a strap is, in millimetres.
const STRAP: f32 = 4.0;

/// Where a beast's trunk is, and its skin if it is drawn as one.
struct Fit {
    axes: Axes,
    skin: Option<Skin>,
}

impl Fit {
    /// The point `out` millimetres outside `ring`'s outline, `angle` round from
    /// the left through the belly (a quarter turn) and over the back (three), and
    /// `shift` along the spine; as far outside the skin too.
    fn outside(&self, ring: &Ring, angle: f32, out: f32, shift: f32) -> Vec3 {
        let way = |out: f32| {
            let deep = (ring.belly + ring.back) as f32 / 2.0 + out;
            let across = ring.half as f32 + out;
            Vec3::X * across * angle.cos() + self.axes.front * deep * angle.sin()
        };
        let middle = middle_of(&self.axes, ring) + self.axes.along * shift;
        // Moved by what a strap there needs, so what stands high keeps its shape.
        let fuller = self.skin.as_ref().map_or(Vec3::ZERO, |skin| {
            let strap = middle + way(STRAP);
            skin.clear_of(strap, way(STRAP).normalize_or_zero(), STRAP) - strap
        });
        middle + way(out) + fuller
    }

    /// How many points a strap has round it: more on a smooth skin, or it would cut
    /// through it between them.
    fn round(&self) -> usize {
        if self.skin.is_some() {
            ROUND * 3
        } else {
            ROUND
        }
    }
}

/// A strap all round `ring`, `(wide, out)`: this wide along the spine, so
/// far off the skin.
fn band(triangles: &mut Vec<Triangle>, fit: &Fit, ring: &Ring, (wide, out): (f32, f32)) {
    let round = |shift: f32| -> Vec<Vec3> {
        let points = fit.round();
        (0..points)
            .map(|at| fit.outside(ring, at as f32 / points as f32 * TAU, out, shift))
            .collect()
    };
    loft(triangles, &[round(-wide / 2.0), round(wide / 2.0)]);
}

/// The saddle's seat over the back from `ring`s `(front, back)`, raised at
/// both ends (pommel and cantle).
fn seat(triangles: &mut Vec<Triangle>, fit: &Fit, (front, back): (Ring, Ring)) {
    const ARC: usize = 6;
    let section = |ring: &Ring, high: f32, nudge: f32| -> Vec<Vec3> {
        let angle = |at: usize| PI + 0.35 + (PI - 0.7) * at as f32 / (ARC - 1) as f32;
        let over = (0..ARC).map(|at| fit.outside(ring, angle(at), high, nudge));
        let under = (0..ARC)
            .rev()
            .map(|at| fit.outside(ring, angle(at), STRAP, nudge));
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
        .map(|((ring, high), nudge)| section(ring, *high, nudge))
        .collect();
    loft(triangles, &stations);
}

/// A bag hanging either side of `ring`, `share` of its depth tall.
fn side_bags(triangles: &mut Vec<Triangle>, fit: &Fit, ring: &Ring, share: f32) {
    let deep = (ring.belly + ring.back) as f32 / 2.0;
    let size = Vec3::new(
        ring.half as f32 * 0.22,
        deep * share / 2.0,
        deep * share * 0.4,
    );
    for side in [0.0, PI] {
        let at = fit.outside(ring, side, size.x, 0.0) + fit.axes.front * deep * 0.1;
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
