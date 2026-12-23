//! A pale belly: along the flanks low down, drawing in between the legs and away
//! under the tail, so it ends nowhere in a straight edge.

use bevy::prelude::*;
use shared::body::{Layout, MAX_BONES, RINGS};

use super::super::super::model::BodyPart;
use super::super::skin::is_bird;
use super::super::{point, trunk};
use super::Body;

/// How far under the trunk the pale begins (`trunk::underside`): along the flank, how
/// much further down between the legs, and how much more again on the outside of one.
const FLANK: f32 = 0.24;
const BETWEEN: f32 = 0.35;
const OUTSIDE: f32 = 0.55;
/// Where it begins on a body that is no animal's: the same all along.
const PLAIN: f32 = 0.15;
/// How far before or behind a leg it begins to draw in, as a share of the way from the
/// hips to the shoulders.
const NEAR: f32 = 0.42;
/// How far behind the hips it ends, as the same share.
const BEHIND: f32 = -0.1;
/// How far under the trunk a leg is its own.
const LEG: f32 = 1.12;

impl Body<'_> {
    /// Whether a point of the trunk, or of the inside of a leg's top, is in the pale.
    pub(super) fn pale_under(&self, part: u32, at: Vec3) -> bool {
        let under = trunk::underside(self.layout, at);
        if self.legs.is_empty() {
            // A bird's rump rises to its tail, and the pale ends before it.
            let rump = match is_bird(self.layout) {
                true => {
                    let long = self.layout.spine.neck_base.max(1) as f32;
                    (0.2 - trunk::along(self.layout, at) / long).max(0.0) * 3.0
                }
                false => 0.0,
            };
            return part == BodyPart::TRUNK && under > PLAIN + rump;
        }
        // The feet of an animal lying low on them are under its trunk too.
        if part > BodyPart::HEAD && (part - 3) as usize % MAX_BONES > 1 {
            return false;
        }
        let shoulders = self.layout.spine.shoulders.max(1) as f32;
        let behind = trunk::along(self.layout, at) / shoulders < BEHIND;
        // Down the front of the breast, narrower than the throat.
        let ring = self.layout.spine.rings[RINGS - 1];
        let breast = trunk::along(self.layout, at) > ring.along as f32
            && under > 0.35
            && at.x.abs() < ring.half as f32 * 0.8;
        breast || under < LEG && !behind && under > edge(&self.legs, at, shoulders)
    }
}

/// The top of each leg.
pub(super) fn leg_tops(layout: &Layout) -> Vec<Vec3> {
    (layout.limbs())
        .map(|limb| point(layout.joints(limb)[0]))
        .collect()
}

/// Where the pale begins at a point: lower the nearer it is to a leg.
fn edge(legs: &[Vec3], at: Vec3, shoulders: f32) -> f32 {
    let away = |top: &Vec3| (top.z - at.z).abs();
    let nearest = (legs.iter()).min_by(|a, b| away(a).total_cmp(&away(b)));
    let Some(top) = nearest else {
        return FLANK;
    };
    let near = smooth(1.0 - (top.z - at.z).abs() / (shoulders * NEAR));
    let outside = smooth(at.x.abs() / top.x.abs().max(1.0));
    FLANK + near * (BETWEEN + OUTSIDE * outside)
}

/// From 0 to 1, easing in and out.
fn smooth(share: f32) -> f32 {
    let t = share.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
