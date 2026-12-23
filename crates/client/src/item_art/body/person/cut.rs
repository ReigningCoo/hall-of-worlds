//! A skin cut straight across an upper arm or a thigh, for the rest of the limb to go
//! on from the very points it was cut at.

use bevy::prelude::*;

use super::super::{Shaped, Triangle};

/// How near two points round a cut are the same one, in millimetres.
const SAME: f32 = 1.0;

/// Where a limb is cut: a point on its bone, the way down it, and how thick it is.
pub(super) struct Cut {
    pub(super) at: Vec3,
    pub(super) along: Vec3,
    pub(super) thick: f32,
}

/// A point of the cut skin and which way is out of it there.
pub(super) type Edge = (Vec3, Vec3);

impl Cut {
    /// How far past the cut a point is.
    fn past(&self, at: Vec3) -> f32 {
        (at - self.at).dot(self.along)
    }

    /// Whether a point is of the limb past the cut, rather than the trunk beside it.
    fn takes(&self, at: Vec3) -> bool {
        let past = self.past(at);
        let off = (at - self.at - self.along * past).length();
        past > 0.0 && past < self.thick * 4.0 && off < self.thick * 1.15
    }

    /// Takes the limb off past the cut, and gives the points round it, in no order.
    pub(super) fn off(&self, skin: &mut Shaped) -> Vec<Edge> {
        let mut edges: Vec<Edge> = Vec::new();
        let faces = std::mem::take(&mut skin.triangles);
        let normals = std::mem::take(&mut skin.normals);
        for (face, out) in faces.into_iter().zip(normals) {
            let taken = face.map(|at| self.takes(at));
            if !taken.contains(&true) {
                skin.triangles.push(face);
                skin.normals.push(out);
                continue;
            }
            if !taken.contains(&false) {
                continue;
            }
            // What is left of it: its kept corners and where its sides are cut, in turn.
            let mut left: Vec<Edge> = Vec::with_capacity(4);
            for corner in 0..3 {
                let next = (corner + 1) % 3;
                if !taken[corner] {
                    left.push((face[corner], out[corner]));
                }
                if taken[corner] != taken[next] {
                    // From the kept end, so both faces along a side cut it alike.
                    let (kept, gone) = if taken[corner] {
                        (next, corner)
                    } else {
                        (corner, next)
                    };
                    let edge = self.between((face[kept], out[kept]), (face[gone], out[gone]));
                    // One a hair's breadth from another is it, or which comes first
                    // round the limb would be a matter of chance.
                    let same = |other: &&Edge| other.0.distance(edge.0) < SAME;
                    let edge = edges.iter().find(same).copied().unwrap_or_else(|| {
                        edges.push(edge);
                        edge
                    });
                    left.push(edge);
                }
            }
            for at in 1..left.len() - 1 {
                let part = [left[0], left[at], left[at + 1]];
                skin.triangles.push(part.map(|(at, _)| at) as Triangle);
                skin.normals.push(part.map(|(_, out)| out));
            }
        }
        edges
    }

    fn between(&self, kept: Edge, gone: Edge) -> Edge {
        let (before, after) = (self.past(kept.0), self.past(gone.0));
        let share = (-before / (after - before)).clamp(0.0, 1.0);
        let out = kept.1.lerp(gone.1, share).normalize_or(kept.1);
        (kept.0.lerp(gone.0, share), out)
    }
}
