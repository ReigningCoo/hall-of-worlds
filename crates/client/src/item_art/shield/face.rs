//! A shield's face in millimetres: its board, front and back, shaped by its
//! profile (flat, dished, curved round the bearer, ridged, rolled at the edge),
//! and where any point of it is, so paint and fittings can sit on it.

use bevy::prelude::*;
use shared::shield::{Profile, ShieldForm};

use super::edge::Edge;
use crate::item_art::ranged::model::{Model, Stuff};

/// How far out each ring of the face is, from the centre to the edge.
const RINGS: [f32; 10] = [0.0, 0.12, 0.25, 0.38, 0.5, 0.62, 0.74, 0.85, 0.93, 1.0];

/// Where a shield's face is: its outline, half sizes and thickness in mm, and
/// its profile.
pub(in crate::item_art) struct Face {
    pub edge: Edge,
    /// Half its width and height.
    pub half: Vec2,
    pub thick: f32,
    profile: Profile,
}

impl Face {
    pub(in crate::item_art) fn of(form: &ShieldForm) -> Self {
        // A thin face is drawn a little thicker, or it is lost at the edge.
        let thick = (form.construction.thickness() as f32 / 10.0).max(4.0);
        Self {
            edge: Edge::of(form.outline()),
            half: Vec2::new(f32::from(form.width), f32::from(form.height)) * 5.0,
            thick,
            profile: form.profile,
        }
    }

    /// How far the board's middle stands out towards the front at a point of
    /// the outline (in its units).
    pub(in crate::item_art) fn bulge(&self, at: Vec2) -> f32 {
        let least = self.half.min_element();
        let out = self.edge.share(at).min(1.0);
        let across = at.x.clamp(-1.0, 1.0);
        match self.profile {
            Profile::Flat => 0.0,
            Profile::Dished => 0.22 * least * (1.0 - out * out),
            Profile::Curved => 0.45 * self.half.x * (1.0 - across * across),
            Profile::Ridged => 0.12 * self.half.x * (1.0 - across.abs()),
            Profile::RolledEdge => {
                let rolled = ((out - 0.86) / 0.14).max(0.0);
                0.15 * least * (1.0 - out * out) - 0.1 * least * rolled * rolled
            }
        }
    }

    /// A point on the front, `lift` mm out from it.
    pub(in crate::item_art) fn front(&self, at: Vec2, lift: f32) -> Vec3 {
        (at * self.half).extend(self.bulge(at) + self.thick / 2.0 + lift)
    }

    /// A point on the back, `drop` mm behind it.
    pub(in crate::item_art) fn back(&self, at: Vec2, drop: f32) -> Vec3 {
        (at * self.half).extend(self.bulge(at) - self.thick / 2.0 - drop)
    }

    /// The face's rings, centre first, in its units.
    fn rings(&self) -> Vec<Vec<Vec2>> {
        RINGS
            .iter()
            .map(|&out| {
                let edge = &self.edge;
                let point = |&p: &Vec2| edge.centre + (p - edge.centre) * out;
                edge.points.iter().map(point).collect()
            })
            .collect()
    }

    /// The board: its front in `front`, its back and edge in `back`.
    pub(in crate::item_art) fn build(&self, model: &mut Model, front: Stuff, back: Stuff) {
        let rings = self.rings();
        let count = self.edge.points.len();
        for pair in rings.windows(2) {
            for at in 0..count {
                let next = (at + 1) % count;
                let [a, b, c, d] = [pair[0][at], pair[0][next], pair[1][next], pair[1][at]];
                let f = |p| self.front(p, 0.0);
                model.face(front, [f(a), f(b), f(c)], Vec3::Z);
                model.face(front, [f(a), f(c), f(d)], Vec3::Z);
                let r = |p| self.back(p, 0.0);
                model.face(back, [r(a), r(b), r(c)], -Vec3::Z);
                model.face(back, [r(a), r(c), r(d)], -Vec3::Z);
            }
        }
        let outer = &rings[rings.len() - 1];
        for at in 0..count {
            let next = (at + 1) % count;
            let (a, b) = (outer[at], outer[next]);
            let out = ((a + b) / 2.0 - self.edge.centre).extend(0.0);
            let [fa, fb, ra, rb] = [
                self.front(a, 0.0),
                self.front(b, 0.0),
                self.back(a, 0.0),
                self.back(b, 0.0),
            ];
            model.face(back, [fa, fb, rb], out);
            model.face(back, [fa, rb, ra], out);
        }
    }

    /// A patch lying on the front between four corners (in its units), kept
    /// inside the outline: paint, strips, a charge.
    pub(in crate::item_art) fn patch(
        &self,
        model: &mut Model,
        stuff: Stuff,
        corners: [Vec2; 4],
        lift: f32,
    ) {
        let [a, b, c, d] = corners;
        let span = (b - a).length().max((d - a).length());
        let along = ((b - a).length() / 0.06).ceil().clamp(2.0, 40.0) as usize;
        let up = ((d - a).length() / 0.06).ceil().clamp(2.0, 40.0) as usize;
        if span < 1e-4 {
            return;
        }
        let at = |i: usize, j: usize| {
            let (u, v) = (i as f32 / along as f32, j as f32 / up as f32);
            let point = a.lerp(b, u).lerp(d.lerp(c, u), v);
            self.front(self.edge.clamp(point, 0.95), lift)
        };
        for i in 0..along {
            for j in 0..up {
                let [p, q, r, s] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                model.face(stuff, [p, q, r], Vec3::Z);
                model.face(stuff, [p, r, s], Vec3::Z);
            }
        }
    }

    /// A straight bar of paint from one point to another, `half` wide.
    pub(in crate::item_art) fn bar(
        &self,
        model: &mut Model,
        stuff: Stuff,
        from: Vec2,
        to: Vec2,
        half: f32,
    ) {
        let side = (to - from).normalize_or(Vec2::X).perp() * half;
        self.patch(
            model,
            stuff,
            [from - side, to - side, to + side, from + side],
            0.8,
        );
    }

    /// A ring of paint round the centre, from one share of the way out to another.
    pub(in crate::item_art) fn band(
        &self,
        model: &mut Model,
        stuff: Stuff,
        inner: f32,
        outer: f32,
        lift: f32,
    ) {
        let steps = 64;
        for step in 0..steps {
            let angle = |n: usize| n as f32 / steps as f32 * std::f32::consts::TAU;
            let (from, to) = (angle(step), angle(step + 1));
            let point = |angle: f32, out: f32| self.front(self.edge.out(angle, out), lift);
            let [a, b, c, d] = [
                point(from, inner),
                point(to, inner),
                point(to, outer),
                point(from, outer),
            ];
            model.face(stuff, [a, b, c], Vec3::Z);
            model.face(stuff, [a, c, d], Vec3::Z);
        }
    }
}
