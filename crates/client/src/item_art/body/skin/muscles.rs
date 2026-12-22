//! The upper legs and the muscles that carry them, worked out from where each leg
//! hangs, its joints and thicknesses and the trunk's rings there, so the young, both
//! sexes and any body between two follow without figures of their own. The haunch
//! runs from the croup down to the stifle, with the hamstrings behind it from the
//! rump to the gaskin; the shoulder lies along the ribs from the withers down to the
//! point of the shoulder, then back to the elbow. The left side only: the skin is
//! mirrored (`surface.rs`).

use bevy::prelude::*;
use shared::body::{Layout, Limb, Role, Side};

use super::super::point;
use super::super::shank::{SHANK_FROM, has_shank};
use super::super::trunk::{self, Axes};
use super::blend::{Blend, Solid};
use super::solid::Section;

/// A leg as the muscles need it.
struct Leg {
    /// Where it hangs from, then each joint down it.
    joints: Vec<Vec3>,
    /// How thick it is at each of those down to the last above the ground.
    thick: Vec<f32>,
    /// The trunk where it hangs: the middle of its ring, half width and half depth.
    middle: Vec3,
    half: f32,
    deep: f32,
}

impl Leg {
    fn of(layout: &Layout, limb: &Limb) -> Self {
        let joints: Vec<Vec3> = layout.joints(limb).into_iter().map(point).collect();
        let bones: Vec<_> = limb.bones.iter().flatten().collect();
        let mut thick = vec![bones[0].radius as f32];
        thick.extend(bones.iter().map(|bone| bone.end_radius as f32));
        let ring = trunk::ring_at(&layout.spine.rings, trunk::along(layout, joints[0]));
        Leg {
            joints,
            thick,
            middle: trunk::middle_of(&Axes::of(layout), &ring),
            half: ring.half as f32,
            deep: (ring.belly + ring.back) as f32 / 2.0,
        }
    }

    /// How far across a muscle this thick lies: against the trunk's side, standing out
    /// of it by `out` of its half width.
    fn across(&self, thick: f32, out: f32) -> f32 {
        (self.half * (1.0 + out) - thick).max(self.joints[1].x * 0.3)
    }

    /// Where the skin ends, inside the shank that has taken over by then (`shank.rs`).
    fn end(&self) -> Section {
        let round = self.thick[2] * 0.6;
        Section::new(self.joints[1].lerp(self.joints[2], 0.88), round, round)
    }

    /// The lower part of the leg inside the skin: from its second joint to its third,
    /// this wide and deep (`Lower`).
    fn lower(&self, shape: &Lower) -> [Section; 4] {
        let (from, to) = (self.joints[1], self.joints[2]);
        let (top, low) = (self.thick[1], self.thick[2]);
        let section = |at: Vec3, thick: f32, (across, deep): (f32, f32)| {
            Section::new(at, thick * across, thick * deep)
        };
        // Its muscle bulges above the middle, then thins quickly to the tendon.
        let bulge = from.lerp(to, 0.3) - Vec3::Z * top * 0.08 * shape.muscle.1;
        let tendon = from.lerp(to, SHANK_FROM);
        [
            section(from, top, shape.joint),
            section(bulge, top, shape.muscle),
            section(tendon, top.lerp(low, 0.85), shape.tendon),
            self.end(),
        ]
    }
}

/// How wide and deep the part of a leg above its hock or knee is, as shares of the
/// thickness the body gives it there: all measured legs are far deeper than wide, the
/// hind ones most (`cargo xtask shapes`).
struct Lower {
    joint: (f32, f32),
    muscle: (f32, f32),
    tendon: (f32, f32),
}

const GASKIN: Lower = Lower {
    joint: (0.74, 1.12),
    muscle: (0.62, 1.04),
    tendon: (0.66, 1.2),
};
const FOREARM: Lower = Lower {
    joint: (0.8, 1.02),
    muscle: (0.7, 0.9),
    tendon: (0.86, 1.02),
};

/// The left legs' upper parts and muscles.
pub(super) fn build(blend: &mut Blend, layout: &Layout) {
    for limb in layout
        .limbs()
        .filter(|limb| limb.side == Side::Left && has_shank(limb))
    {
        let leg = Leg::of(layout, limb);
        match limb.role {
            Role::Hindleg => haunch(blend, &leg),
            _ => shoulder(blend, &leg),
        }
    }
}

/// The haunch, the hamstrings behind it and the gaskin below.
fn haunch(blend: &mut Blend, leg: &Leg) {
    let (hip, stifle, hock) = (leg.joints[0], leg.joints[1], leg.joints[2]);
    let (top, knee) = (leg.thick[0], leg.thick[1]);
    let soft = top * 0.8;
    let wide = (leg.half * 0.42).min(top * 0.9);
    // From high on the croup, over the hip, to the stifle and on down.
    let croup = Vec3::new(
        leg.across(wide, -0.06),
        leg.middle.y + leg.deep * 0.35,
        hip.z + top * 0.1,
    );
    let thigh = hip.lerp(stifle, 0.55);
    let thigh = Vec3::new(leg.across(wide, 0.04), thigh.y, thigh.z - top * 0.12);
    let croup = Section::new(croup, wide, top * 0.95);
    let thigh = Section::new(thigh, wide, top * 1.12);
    let [mut knee_at, belly, tendon, end] = leg.lower(&GASKIN);
    // A stout animal's hams come in to its narrow legs gradually.
    knee_at.at.x = knee_at.at.x.lerp(thigh.at.x, 0.4);
    let down = [croup, thigh, knee_at, belly, tendon, end];
    blend.add(Solid::chain(&down), soft);
    // The hamstrings, down the back of it, gone into the gaskin well above the hock:
    // any lower or softer and their join swells it.
    let seat = Vec3::new(
        leg.across(wide * 0.8, -0.18),
        hip.y + top * 0.4,
        hip.z - top * 0.62,
    );
    let seat = Section::new(seat, wide * 0.8, top * 0.62);
    let behind = stifle.lerp(hock, 0.3) - Vec3::Z * knee * 0.35;
    let behind = Section::new(behind, knee * 0.3, knee * 0.4);
    blend.add(Solid::chain(&[seat, behind]), top * 0.6);
}

/// The shoulder blade's muscle, the upper arm and the forearm.
fn shoulder(blend: &mut Blend, leg: &Leg) {
    let (root, elbow) = (leg.joints[0], leg.joints[1]);
    let top = leg.thick[0];
    let soft = top * 0.8;
    let wide = (leg.half * 0.36).min(top * 0.8);
    let blade = Vec3::new(
        leg.across(wide * 0.8, -0.12),
        leg.middle.y + leg.deep * 0.5,
        root.z - top * 0.35,
    );
    // The point of the shoulder: in front of and below where the leg hangs.
    let front = Vec3::new(
        leg.across(wide, 0.02),
        root.y.lerp(elbow.y, 0.45),
        root.z + top * 0.35,
    );
    let blade = Section::new(blade, wide * 0.8, top * 0.85);
    let front = Section::new(front, wide, top * 1.05);
    let [bend, belly, tendon, end] = leg.lower(&FOREARM);
    let down = [blade, front, bend, belly, tendon, end];
    blend.add(Solid::chain(&down), soft);
}
