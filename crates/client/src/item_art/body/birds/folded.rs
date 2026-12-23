//! How a wing is folded: its bones in a flat Z along the body's side, from the shoulder
//! back to the elbow, forwards to the wrist at the breast and back along the wing's
//! lower edge; and where a place on it is, lying on the body.

use bevy::prelude::*;
use shared::body::{Layout, Side};

use super::super::trunk::Axes;
use super::super::{Skin, skin};
use crate::common::rig::WingBone;

/// Places on a folded wing: how far along the body, in the back's length from the hips,
/// and how far round it from the back, in degrees.
pub(super) const SHOULDER: Vec2 = Vec2::new(0.78, 32.0);
pub(super) const ELBOW: Vec2 = Vec2::new(0.38, 38.0);
pub(super) const WRIST: Vec2 = Vec2::new(0.9, 88.0);
pub(super) const HAND: Vec2 = Vec2::new(0.42, 104.0);
/// Where the longest feathers end.
pub(super) const TIP: Vec2 = Vec2::new(-0.66, 60.0);

/// How far off the body a folded wing lies, in the chest's half width.
const OFF: f32 = 0.1;

/// A body's left side, for a wing to lie on.
pub(super) struct Flank {
    axes: Axes,
    trunk: Option<Skin>,
    pub(super) long: f32,
    pub(super) half: Vec2,
    /// How much of a usual rump it has.
    behind: f32,
}

impl Flank {
    pub(super) fn of(layout: &Layout) -> Self {
        let (across, deep) = layout.spine.chest.half;
        Flank {
            axes: Axes::of(layout),
            // One changing into or out of a bird is not one yet.
            trunk: Skin::of_trunk(layout).filter(|_| skin::is_bird(layout)),
            long: layout.spine.neck_base as f32,
            half: Vec2::new(across as f32, deep as f32),
            behind: skin::behind(layout) / 0.46,
        }
    }

    /// The point at this place, `off` further out than the wing, and the way out there.
    pub(super) fn on(&self, mut place: Vec2, off: f32) -> (Vec3, Vec3) {
        if place.x < 0.0 {
            place.x *= self.behind;
        }
        let (sin, cos) = place.y.to_radians().sin_cos();
        let way = Vec3::X * sin - self.axes.front * cos;
        // The rump rises towards its tip (`skin/bird.rs`), and they lie round it.
        let rise = (0.1 - place.x).clamp(0.0, 0.5) * self.half.y * 0.75;
        let from = self.axes.at(place.x * self.long) - self.axes.front * rise;
        let round = self.half.x * self.half.y
            / Vec2::new(self.half.y * sin, self.half.x * cos)
                .length()
                .max(1.0);
        let body = match &self.trunk {
            Some(trunk) => trunk.leaves(from, way, round * 2.0),
            None => round,
        };
        // Past the rump the feathers go on over the tail, drawing together.
        let past = (0.1 - place.x).max(0.0);
        let least = self.half.x * (0.68 - past * 0.7).max(0.16);
        let far = body.max(least) + self.half.x * OFF + off;
        let out = way / Vec3::new(self.half.x, self.half.y, self.half.y);
        (from + way * far, (out * self.half.x).normalize_or(way))
    }
}

/// A wing's joint: which it is, the one it hangs from (the trunk if none), and its bone
/// or, for one that turns feathers, a way along them.
pub(in crate::item_art) struct WingJoint {
    pub(in crate::item_art) side: Side,
    pub(in crate::item_art) bone: WingBone,
    pub(in crate::item_art) on: Option<WingBone>,
    pub(in crate::item_art) from: Vec3,
    pub(in crate::item_art) to: Vec3,
}

/// Both folded wings' joints, each after the one it hangs from.
pub(in crate::item_art) fn wing_joints(layout: &Layout) -> Vec<WingJoint> {
    let flank = Flank::of(layout);
    let [shoulder, elbow, wrist, hand] =
        [SHOULDER, ELBOW, WRIST, HAND].map(|place| flank.on(place, 0.0).0);
    let back = -flank.axes.along * flank.long * 0.3;
    let joints = [
        (WingBone::Arm, None, shoulder, elbow),
        (WingBone::Forearm, Some(WingBone::Arm), elbow, wrist),
        (WingBone::Hand, Some(WingBone::Forearm), wrist, hand),
        (WingBone::Inner, Some(WingBone::Arm), elbow, elbow + back),
        (
            WingBone::Outer,
            Some(WingBone::Forearm),
            wrist,
            wrist + back,
        ),
    ];
    (Side::BOTH.into_iter())
        .flat_map(|side| {
            let on = move |at: Vec3| at.with_x(at.x * side.sign() as f32);
            joints.map(|(bone, hung, from, to)| WingJoint {
                side,
                bone,
                on: hung,
                from: on(from),
                to: on(to),
            })
        })
        .collect()
}
