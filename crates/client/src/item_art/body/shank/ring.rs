//! Ovals along a leg, deeper behind than in front where a joint or tendon is, joined
//! into one smooth surface. Where a ring lies along the skin its points are moved onto
//! it and shaded as it is, so nothing shows where the leg leaves the skin.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::{Shaped, Skin};

/// Points round a leg.
const POINTS: usize = 8;

/// One oval round a leg.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ring {
    pub(super) at: Vec3,
    /// Down the leg.
    pub(super) along: Vec3,
    /// How far it is from its middle to its side, front and back.
    pub(super) across: f32,
    pub(super) front: f32,
    pub(super) back: f32,
    /// How much it lies along the skin instead: 1 wholly, 0 not at all.
    pub(super) on_skin: f32,
    /// Drawn in by this share, to hide where it begins.
    pub(super) sunk: f32,
}

impl Ring {
    fn points(&self, skin: &Skin) -> [Vec3; POINTS] {
        let deep = self.along.cross(Vec3::X).normalize_or(Vec3::Z);
        std::array::from_fn(|at| {
            let (sin, cos) = (at as f32 / POINTS as f32 * TAU).sin_cos();
            let reach = if sin > 0.0 { self.front } else { self.back };
            let own = Vec3::X * cos * self.across + deep * sin * reach;
            let long = own.length();
            let way = own / long.max(0.001);
            let mut to_skin = long;
            if self.on_skin > 0.0 {
                for _ in 0..4 {
                    to_skin -= skin.outside(self.at + way * to_skin);
                    to_skin = to_skin.clamp(long * 0.5, long * 1.5);
                }
            }
            let long = long.lerp(to_skin, self.on_skin) * (1.0 - self.sunk);
            self.at + way * long
        })
    }
}

/// The surface through these rings, open at both ends: they are inside the skin and the
/// foot.
pub(super) fn loft(body: &mut Shaped, rings: &[Ring], skin: &Skin) {
    let points: Vec<[Vec3; POINTS]> = rings.iter().map(|ring| ring.points(skin)).collect();
    let last = rings.len() - 1;
    let normal = |ring: usize, at: usize| {
        let (next, before) = ((at + 1) % POINTS, (at + POINTS - 1) % POINTS);
        let round = points[ring][next] - points[ring][before];
        let down = points[(ring + 1).min(last)][at] - points[ring.saturating_sub(1)][at];
        let own = round.cross(down).normalize_or(Vec3::Z);
        let on = rings[ring].on_skin;
        if on <= 0.0 {
            return own;
        }
        let out = skin.way_out(points[ring][at], rings[ring].across * 0.2);
        own.lerp(out, on).normalize_or(own)
    };
    let normals: Vec<[Vec3; POINTS]> = (0..rings.len())
        .map(|ring| std::array::from_fn(|at| normal(ring, at)))
        .collect();
    for ring in 0..last {
        for at in 0..POINTS {
            let next = (at + 1) % POINTS;
            let corners = [(ring, at), (ring, next), (ring + 1, next), (ring + 1, at)];
            for face in [[0, 1, 2], [0, 2, 3]] {
                let face = face.map(|corner| corners[corner]);
                body.triangles.push(face.map(|(ring, at)| points[ring][at]));
                body.normals.push(face.map(|(ring, at)| normals[ring][at]));
            }
        }
    }
}
