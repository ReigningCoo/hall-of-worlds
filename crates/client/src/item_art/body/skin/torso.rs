//! An upright trunk through its rings: half an oval in front of the spine and half
//! behind, as clothes are fitted to it (`trunk::Girth`). Plain, it is that outline;
//! carved, it is smooth from ring to ring, rounded off between the legs, with the
//! hollow of the spine, the breastbone and the cleft of the seat drawn into it.

use bevy::prelude::*;
use shared::body::{Layout, RINGS};

use super::super::person::build::Build;
use super::super::trunk::Axes;
use super::solid::ball;

/// How much of the outline's depth in front and behind is left at the hips, for the
/// belly to slope in to and the seat to stand out from.
const HIPS: (f32, f32) = (0.86, 0.84);
/// How far inside the outline a carved trunk is, as a share of its width: about 3 mm.
const INSET: f32 = 0.018;

#[derive(Clone, Debug)]
pub(super) struct Torso {
    base: Vec3,
    along: Vec3,
    front: Vec3,
    /// Each ring's place along the spine, half width, and how far its front and back
    /// are from its middle.
    rings: [Vec4; RINGS],
    /// How far each ring's middle is in front of the spine: 0 upright.
    ahead: [f32; RINGS],
    carved: bool,
    /// How far up from its lowest ring it is rounded off, if it is.
    round: f32,
    /// A millimetre on a person, on this body: across and along it.
    unit: Vec2,
    /// How deep its lines are drawn in, and the one under the chest.
    lines: f32,
    under: f32,
}

impl Torso {
    /// As worn things are made to fit it.
    pub(super) fn plain(layout: &Layout) -> Self {
        let axes = Axes::of(layout);
        // Leaning towards level, one oval round the ring's middle (`trunk::build`).
        let level = layout.spine.pitch.clamp(0, 90) as f32 / 90.0;
        let rings = layout.spine.rings;
        let ahead = rings.map(|ring| level * (ring.belly - ring.back) as f32 / 2.0);
        let half = |at: usize| {
            let ring = rings[at];
            let (front, back) = (ring.belly as f32, ring.back as f32);
            let across = (ring.half as f32).max(1.0);
            let (front, back) = (front - ahead[at], back + ahead[at]);
            Vec4::new(ring.along as f32, across, front.max(1.0), back.max(1.0))
        };
        let neck = layout.spine.neck_base as f32;
        Torso {
            base: axes.at(0.0),
            along: axes.along,
            front: axes.front,
            rings: std::array::from_fn(half),
            ahead,
            carved: false,
            round: 0.0,
            unit: Vec2::new(layout.spine.chest.half.0 as f32 / 160.0, neck / 550.0),
            lines: 1.0,
            under: 1.0,
        }
    }

    /// As the skin is, on legs or not.
    pub(super) fn carved(layout: &Layout, legs: bool) -> Self {
        let mut torso = Torso::plain(layout);
        torso.carved = true;
        let build = Build::of(layout);
        (torso.lines, torso.under) = (build.lines, build.under);
        let waist = (layout.spine.waist.along as f32).max(1.0);
        let inset = layout.spine.chest.half.0 as f32 * INSET;
        for ring in &mut torso.rings {
            let [across, front, back] = build.trunk(layout, ring.x);
            *ring *= Vec4::new(1.0, across, front, back);
            if legs {
                let low = (1.0 - ring.x / waist).clamp(0.0, 1.0);
                ring.z *= 1.0 + (HIPS.0 - 1.0) * low;
                ring.w *= 1.0 + (HIPS.1 - 1.0) * low;
            }
            *ring = (*ring - Vec4::new(0.0, inset, inset, inset)).max(Vec4::new(
                f32::MIN,
                1.0,
                1.0,
                1.0,
            ));
        }
        // The shoulders' own round and the neck's stand out of these, less steeply.
        for (at, share) in [(RINGS - 2, build.slope[0]), (RINGS - 1, build.slope[1])] {
            let [along, across, front, back] = torso.rings[at].to_array();
            torso.rings[at] = Vec4::new(along, across * share, front * share, back * share);
        }
        if legs {
            torso.round = -torso.rings[0].x;
        }
        torso
    }

    /// How far the outline is behind the hips.
    pub(super) fn hips(&self) -> f32 {
        self.ring_at(0.0).0.w / if self.round > 0.0 { HIPS.1 } else { 1.0 }
    }

    /// The ring this far along, and how far its middle is in front of the spine.
    fn ring_at(&self, along: f32) -> (Vec4, f32) {
        let rings = &self.rings;
        let next = (rings.iter().position(|ring| ring.x > along)).unwrap_or(RINGS - 1);
        let next = next.max(1);
        let (a, b) = (rings[next - 1], rings[next]);
        let share = ((along - a.x) / (b.x - a.x).max(1.0)).clamp(0.0, 1.0);
        let ahead = self.ahead[next - 1] + (self.ahead[next] - self.ahead[next - 1]) * share;
        if !self.carved {
            return (a.lerp(b, share), ahead);
        }
        let slope = |at: usize| slope(rings, at) * (b.x - a.x);
        let (t2, t3) = (share * share, share * share * share);
        let ring = a * (2.0 * t3 - 3.0 * t2 + 1.0)
            + slope(next - 1) * (t3 - 2.0 * t2 + share)
            + b * (3.0 * t2 - 2.0 * t3)
            + slope(next) * (t3 - t2);
        (ring, ahead)
    }

    pub(super) fn outside(&self, point: Vec3) -> f32 {
        let from = point - self.base;
        let up = from.dot(self.along);
        let (first, last) = (self.rings[0].x, self.rings[RINGS - 1].x);
        let (ring, ahead) = self.ring_at(up.clamp(first, last));
        let at = Vec2::new(from.x, from.dot(self.front) - ahead);
        let deep = if at.y >= 0.0 { ring.z } else { ring.w };
        if !self.carved {
            let round = ball(at.extend(0.0), Vec3::new(ring.y, deep, 1e6));
            return round.max(up - last).max(first - up);
        }
        let below = (first + self.round - up).max(0.0);
        let past = (up - last).max(0.0);
        let (past, long) = match below > 0.0 {
            true => (below, self.round.max(1.0)),
            false => (past, ring.y.min(deep) * 0.3),
        };
        let round = ball(at.extend(past), Vec3::new(ring.y, deep, long));
        round + self.hollows(at, up, at.y / deep)
    }

    /// How deep the skin is drawn in here; `out` how far to the front (1) or the back
    /// (-1).
    fn hollows(&self, at: Vec2, up: f32, out: f32) -> f32 {
        let (across, up) = (at.x / self.unit.x, up / self.unit.y);
        let near = |far: f32, wide: f32| (-(far / wide).powi(2)).exp();
        let within = |from: f32, to: f32, soft: f32| {
            let ease =
                |t: f32| t.clamp(0.0, 1.0) * t.clamp(0.0, 1.0) * (3.0 - 2.0 * t.clamp(0.0, 1.0));
            ease((up - from) / soft) * ease((to - up) / soft)
        };
        let hollow = if out < 0.0 {
            let spine = 9.0 * near(across, 24.0) * within(20.0, 520.0, 150.0);
            let cleft = 16.0 * near(across, 20.0) * within(-130.0, 50.0, 70.0);
            spine * self.lines + cleft
        } else {
            let breastbone = 6.0 * near(across, 22.0) * within(310.0, 500.0, 50.0);
            // Under the breast, rising to the armpits.
            let under = up - 315.0 - across * 0.18;
            let breast = 4.5 * near(under, 34.0) * near(across, 150.0);
            let belly = 3.0 * near(across, 18.0) * within(90.0, 320.0, 60.0);
            (breastbone + belly) * self.lines + breast * self.under
        };
        hollow * self.unit.x * (out.abs() * 1.6 - 0.2).clamp(0.0, 1.0)
    }

    /// The box it is in.
    pub(super) fn bounds(&self) -> [Vec3; 2] {
        (self.rings.iter().zip(self.ahead)).fold(
            [Vec3::MAX, Vec3::MIN],
            |[low, high], (ring, ahead)| {
                let at = self.base + self.along * ring.x + self.front * ahead;
                let round = ring.z.max(ring.w);
                let reach = Vec3::new(ring.y, round * self.front.y.abs() + 10.0, round);
                [low.min(at - reach), high.max(at + reach)]
            },
        )
    }
}

/// How fast a ring's sizes change along the spine there: level where they turn from
/// growing to shrinking, so none is passed between two rings.
fn slope(rings: &[Vec4; RINGS], at: usize) -> Vec4 {
    let step = |from: usize| {
        let (a, b) = (rings[from], rings[from + 1]);
        (b - a) / (b.x - a.x).max(1.0)
    };
    if at == 0 || at == RINGS - 1 {
        return step(at.min(RINGS - 2));
    }
    let (before, after) = (step(at - 1), step(at));
    Vec4::from_array(std::array::from_fn(|way| {
        let (p, q) = (before[way], after[way]);
        if p * q <= 0.0 {
            0.0
        } else {
            2.0 * p * q / (p + q)
        }
    }))
}
