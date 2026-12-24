//! Things laid on a smooth surface that is told by two numbers a place (how far along a
//! fish and how far round it, how far round an ooze and how far up): lines, spots and
//! domes, just off it.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::Triangle;
use super::details::outwards;

/// A surface: the point at each place of it.
pub(super) struct Laid<F: Fn(Vec2) -> Vec3> {
    pub(super) point: F,
    /// A point inside it by each place, to tell which way is out.
    pub(super) inside: Vec3,
    /// How far to look beside a place for which way it faces.
    pub(super) step: Vec2,
}

impl<F: Fn(Vec2) -> Vec3> Laid<F> {
    /// The point at a place and the way out of the surface there.
    pub(super) fn on(&self, place: Vec2) -> (Vec3, Vec3) {
        let at = (self.point)(place);
        let along = |way: Vec2| (self.point)(place + way) - (self.point)(place - way);
        let out = along(self.step * Vec2::X).cross(along(self.step * Vec2::Y));
        let from = self.inside * Vec3::new(1.0, 1.0, 0.0) + Vec3::Z * at.z;
        let out = out.normalize_or((at - from).normalize_or(Vec3::Y));
        (at, out * if out.dot(at - from) < 0.0 { -1.0 } else { 1.0 })
    }

    /// A line through these places, half as wide as `half` says of how far along it is
    /// (0 to 1), this far off the surface.
    pub(super) fn strip(
        &self,
        path: &[Vec2],
        half: impl Fn(f32) -> f32,
        off: f32,
    ) -> Vec<Triangle> {
        let last = path.len() - 1;
        let row = |at: usize| {
            let (on, out) = self.on(path[at]);
            let way = self.on(path[(at + 1).min(last)]).0 - self.on(path[at.saturating_sub(1)]).0;
            let across = out.cross(way).normalize_or(Vec3::X) * half(at as f32 / last as f32);
            ([on + out * off + across, on + out * off - across], out)
        };
        (0..last)
            .flat_map(|at| {
                let (([a, b], out), ([c, d], _)) = (row(at), row(at + 1));
                [[a, b, d], [a, d, c]].map(|face| outwards(face, out))
            })
            .collect()
    }

    /// A dome at a place, this wide and this high in the middle.
    pub(super) fn dome(
        &self,
        place: Vec2,
        half: f32,
        [rim, top]: [f32; 2],
        points: usize,
    ) -> Vec<Triangle> {
        let (at, out) = self.on(place);
        let across = out.any_orthonormal_vector();
        let up = out.cross(across);
        let on = |point: usize| {
            let (sin, cos) = (point as f32 / points as f32 * TAU).sin_cos();
            at + (across * cos + up * sin) * half + out * rim
        };
        (0..points)
            .map(|point| outwards([on(point), on(point + 1), at + out * top], out))
            .collect()
    }
}
