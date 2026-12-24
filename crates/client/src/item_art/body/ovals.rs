//! A smooth surface through ovals along a line: a reptile's tail and lower legs, and the
//! whole of a snake. An oval may lie on the skin it goes on from instead, shaded as that
//! is, so nothing shows where it leaves it.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{Shaped, Skin};

/// One oval across the line.
#[derive(Clone, Copy, Debug)]
pub(super) struct Oval {
    pub(super) at: Vec3,
    /// On along the line, and the way its top is, square to that.
    pub(super) along: Vec3,
    pub(super) top: Vec3,
    /// How far it is from its middle to its sides, its top and its bottom.
    pub(super) across: f32,
    pub(super) up: f32,
    pub(super) down: f32,
    /// How flat its bottom is: 0 round, 1 a box's.
    pub(super) flat: f32,
    /// Whether it lies on the skin instead.
    pub(super) on_skin: bool,
}

impl Oval {
    /// One as wide and as high as these all round.
    pub(super) fn new(at: Vec3, along: Vec3, top: Vec3, across: f32, high: f32) -> Self {
        let along = along.normalize_or(Vec3::Z);
        Oval {
            at,
            along,
            top: (top - along * top.dot(along)).normalize_or(Vec3::Y),
            across,
            up: high,
            down: high,
            flat: 0.0,
            on_skin: false,
        }
    }

    pub(super) fn on_skin(self) -> Self {
        Oval {
            on_skin: true,
            ..self
        }
    }

    /// Its point this far round it, in turns: from its side (0) over its top (¼).
    pub(super) fn point(&self, turn: f32) -> Vec3 {
        let (sin, cos) = (turn * TAU).sin_cos();
        let side = self.top.cross(self.along);
        let (reach, sin) = match sin > 0.0 {
            true => (self.up, sin),
            false => (self.down, -(-sin).powf(1.0 - 0.6 * self.flat)),
        };
        self.at + side * cos * self.across + self.top * sin * reach
    }
}

/// The surface through these, with this many corners round it; its ends closed or not.
/// Where they lie on a skin, on this one.
pub(super) fn through(
    ovals: &[Oval],
    corners: usize,
    skin: Option<&Skin>,
    closed: [bool; 2],
) -> Shaped {
    let last = ovals.len() - 1;
    let mut points: Vec<Vec<Vec3>> = Vec::with_capacity(ovals.len());
    for oval in ovals {
        let round = (0..corners).map(|corner| oval.point(corner as f32 / corners as f32));
        points.push(match skin.filter(|_| oval.on_skin) {
            Some(skin) => round.map(|at| onto(skin, oval, at)).collect(),
            None => round.collect(),
        });
    }
    let normal = |ring: usize, at: usize| {
        let oval = &ovals[ring];
        if let Some(skin) = skin.filter(|_| oval.on_skin) {
            return skin.way_out(points[ring][at], oval.across * 0.2);
        }
        let round = points[ring][(at + 1) % corners] - points[ring][(at + corners - 1) % corners];
        let on = points[(ring + 1).min(last)][at] - points[ring.saturating_sub(1)][at];
        round.cross(on).normalize_or(oval.top)
    };
    let normals: Vec<Vec<Vec3>> = (0..=last)
        .map(|ring| (0..corners).map(|at| normal(ring, at)).collect())
        .collect();
    let mut surface = Shaped::default();
    for ring in 0..last {
        for at in 0..corners {
            let next = (at + 1) % corners;
            for face in [
                [(ring, at), (ring, next), (ring + 1, next)],
                [(ring, at), (ring + 1, next), (ring + 1, at)],
            ] {
                (surface.triangles).push(face.map(|(ring, at)| points[ring][at]));
                (surface.normals).push(face.map(|(ring, at)| normals[ring][at]));
            }
        }
    }
    for (ring, way) in [(0, -1.0), (last, 1.0)] {
        if !closed[usize::from(ring > 0)] {
            continue;
        }
        let (middle, out) = (ovals[ring].at, ovals[ring].along * way);
        for at in 0..corners {
            let next = (at + 1) % corners;
            let (a, b) = if way > 0.0 { (at, next) } else { (next, at) };
            (surface.triangles).push([middle, points[ring][a], points[ring][b]]);
            (surface.normals).push([out, normals[ring][a], normals[ring][b]]);
        }
    }
    surface
}

/// The skin where a line from an oval's middle through this point leaves it.
fn onto(skin: &Skin, oval: &Oval, at: Vec3) -> Vec3 {
    let long = at.distance(oval.at).max(0.001);
    let way = (at - oval.at) / long;
    oval.at + way * skin.leaves(oval.at, way, long * 2.0)
}
