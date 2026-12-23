//! Ovals along an arm or a leg, joined into one smooth surface going on from where the
//! body's skin is cut for it (`cut.rs`).

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::{Shaped, Triangle};
use super::cut::Edge;

/// Points round a limb.
pub(super) const POINTS: usize = 10;

/// One oval round a limb: how far it is from its middle to its outer and inner side,
/// its front and its back.
#[derive(Clone, Copy, Debug)]
pub(super) struct Oval {
    pub(super) at: Vec3,
    /// Down the limb.
    pub(super) along: Vec3,
    pub(super) outer: f32,
    pub(super) inner: f32,
    pub(super) front: f32,
    pub(super) back: f32,
}

impl Oval {
    /// Round `radius`, its outer and inner sides, front and back shares of that.
    pub(super) fn new(at: Vec3, along: Vec3, radius: f32, shares: [f32; 4]) -> Self {
        let [outer, inner, front, back] = shares.map(|share| share * radius);
        Oval {
            at,
            along,
            outer,
            inner,
            front,
            back,
        }
    }

    /// Across it to the left, and to the front.
    fn ways(&self) -> (Vec3, Vec3) {
        let deep = (Vec3::Z - self.along * self.along.z).normalize_or(Vec3::Y);
        (deep.cross(self.along).normalize_or(Vec3::X), deep)
    }

    pub(super) fn points(&self) -> [Vec3; POINTS] {
        let (left, deep) = self.ways();
        // Out of the body on either side of it.
        let side = if self.at.x < 0.0 { -1.0 } else { 1.0 };
        std::array::from_fn(|at| {
            let (sin, cos) = (at as f32 / POINTS as f32 * TAU).sin_cos();
            let across = match cos * side > 0.0 {
                true => self.outer,
                false => self.inner,
            };
            let reach = if sin > 0.0 { self.front } else { self.back };
            self.at + left * cos * across + deep * sin * reach
        })
    }

    /// How far round it a point is, from 0 to 1 as its own points go.
    fn round(&self, at: Vec3) -> f32 {
        let (left, deep) = self.ways();
        let from = at - self.at;
        (from.dot(deep).atan2(from.dot(left)) / TAU).rem_euclid(1.0)
    }
}

/// The surface from the cut skin's edge through these ovals and then these rings (a
/// foot's), closed at its end, or open where that is inside something.
pub(super) fn loft(
    body: &mut Shaped,
    mut edge: Vec<Edge>,
    ovals: &[Oval],
    on: Vec<[Vec3; POINTS]>,
    closed: bool,
) {
    let mut points: Vec<[Vec3; POINTS]> = ovals.iter().map(Oval::points).collect();
    points.extend(on);
    let last = points.len() - 1;
    let normal = |oval: usize, at: usize| {
        let (next, before) = ((at + 1) % POINTS, (at + POINTS - 1) % POINTS);
        let round = points[oval][next] - points[oval][before];
        let down = points[(oval + 1).min(last)][at] - points[oval.saturating_sub(1)][at];
        round.cross(down).normalize_or(Vec3::Z)
    };
    let rings: Vec<[Edge; POINTS]> = (0..=last)
        .map(|oval| std::array::from_fn(|at| (points[oval][at], normal(oval, at))))
        .collect();
    edge.sort_by(|a, b| ovals[0].round(a.0).total_cmp(&ovals[0].round(b.0)));
    join(body, &edge, &rings[0], &ovals[0]);
    for pair in rings.windows(2) {
        for at in 0..POINTS {
            let next = (at + 1) % POINTS;
            let [above, below] = [&pair[0], &pair[1]];
            add(body, [above[at], above[next], below[next]]);
            add(body, [above[at], below[next], below[at]]);
        }
    }
    if closed {
        let end = &rings[last];
        let middle = points[last].iter().sum::<Vec3>() / POINTS as f32;
        let before = points[last - 1].iter().sum::<Vec3>() / POINTS as f32;
        let way = (middle - before).normalize_or(Vec3::NEG_Y);
        for at in 0..POINTS {
            add(body, [end[at], end[(at + 1) % POINTS], (middle, way)]);
        }
    }
}

/// Joins the cut skin's points to an oval's, both in turn round it: always on from
/// whichever is behind.
fn join(body: &mut Shaped, edge: &[Edge], ring: &[Edge; POINTS], oval: &Oval) {
    if edge.len() < 3 {
        return;
    }
    let (mut above, mut below) = (0, 0);
    let round = |at: usize| match at < edge.len() {
        true => oval.round(edge[at].0),
        false => 1.0 + oval.round(edge[0].0),
    };
    while above < edge.len() || below < POINTS {
        let (from, to) = (edge[above % edge.len()], ring[below % POINTS]);
        let next_below = (below + 1) as f32 / POINTS as f32;
        if below >= POINTS || (above < edge.len() && round(above + 1) < next_below) {
            above += 1;
            add(body, [from, edge[above % edge.len()], to]);
        } else {
            below += 1;
            add(body, [from, ring[below % POINTS], to]);
        }
    }
}

fn add(body: &mut Shaped, face: [Edge; 3]) {
    body.triangles.push(face.map(|(at, _)| at) as Triangle);
    body.normals.push(face.map(|(_, out)| out));
}
