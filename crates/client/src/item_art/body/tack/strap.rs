//! A strap pulled tight all round a body: flat between what stands out, as leather
//! is, with a real width and thickness.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::Triangle;
use super::fit::Fit;
use super::shapes::quad;

/// Points round a strap.
const POINTS: usize = 32;

/// Where a strap goes: round `middle`, square to `along`, from the way `side` round
/// towards the way `under`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Round {
    pub(super) middle: Vec3,
    pub(super) along: Vec3,
    pub(super) side: Vec3,
    pub(super) under: Vec3,
}

impl Round {
    /// Round the trunk this share of the way along it.
    pub(super) fn trunk(fit: &Fit, share: f32) -> Self {
        Round {
            middle: fit.middle(share),
            along: fit.axes.along,
            side: Vec3::X,
            under: fit.axes.front,
        }
    }

    /// The way out at a point round it.
    fn way(&self, at: f32) -> Vec3 {
        let (sin, cos) = (at / POINTS as f32 * TAU).sin_cos();
        self.side * cos + self.under * sin
    }

    /// How far out a tight strap `shift` along from the middle is, at each point.
    fn tight(&self, fit: &Fit, shift: f32) -> [f32; POINTS] {
        let middle = self.middle + self.along * shift;
        let reach: [f32; POINTS] =
            std::array::from_fn(|at| fit.reach(middle, self.way(at as f32)) + fit.clear);
        // Out to the line between any two points either side that passes over it.
        std::array::from_fn(|at| {
            let mut out = reach[at];
            for before in 1..POINTS / 2 {
                for after in 1..POINTS / 2 - before {
                    let a = reach[(at + POINTS - before) % POINTS];
                    let b = reach[(at + after) % POINTS];
                    let turn = |points: usize| points as f32 / POINTS as f32 * TAU;
                    let (p, q) = (turn(before), turn(after));
                    let over = a * b * (p + q).sin() / (a * p.sin() + b * q.sin()).max(1.0);
                    out = out.max(over);
                }
            }
            out
        })
    }

    /// How long a tight strap there is.
    pub(super) fn length(&self, fit: &Fit) -> f32 {
        let tight = self.tight(fit, 0.0);
        let point = |at: usize| self.way(at as f32) * tight[at % POINTS];
        (0..POINTS)
            .map(|at| point(at).distance(point(at + 1)))
            .sum()
    }

    /// Adds the strap, `wide` along the body and `thick`, and gives the point outside
    /// its middle on the `under` side, for what hangs there. A girth goes `up` the sides
    /// only so far, as a share of the way to the top, where what it holds covers it.
    pub(super) fn strap(
        &self,
        triangles: &mut Vec<Triangle>,
        fit: &Fit,
        [wide, thick]: [f32; 2],
        up: f32,
    ) -> Vec3 {
        // Each edge's points inside and outside: the inside let into the skin, so no
        // light shows under it.
        let shifts = [-wide / 2.0, wide / 2.0];
        let [centre, first, last] = [0.0, shifts[0], shifts[1]].map(|at| self.tight(fit, at));
        let edges = [0, 1].map(|edge| {
            let middle = self.middle + self.along * shifts[edge];
            std::array::from_fn::<[Vec3; 2], POINTS, _>(|at| {
                let way = self.way(at as f32);
                // Over what swells between its edges.
                let swell = (centre[at] - (first[at] + last[at]) / 2.0).max(0.0);
                let tight = [first, last][edge][at];
                [tight - fit.clear * 2.0, tight + swell + thick].map(|out| middle + way * out)
            })
        });
        let [behind, before] = &edges;
        for at in 0..POINTS {
            if self.way(at as f32 + 0.5).dot(self.under) < -up {
                continue;
            }
            let next = (at + 1) % POINTS;
            let outside = [
                behind[at][1],
                behind[next][1],
                before[next][1],
                before[at][1],
            ];
            quad(triangles, outside, self.way(at as f32 + 0.5));
            for (edge, out) in [(behind, -self.along), (before, self.along)] {
                let side = [edge[at][0], edge[next][0], edge[next][1], edge[at][1]];
                quad(triangles, side, out);
            }
        }
        let under = POINTS / 4;
        (behind[under][1] + before[under][1]) / 2.0
    }
}
