//! How a wing is folded: its bones in a flat Z along the body's side, from the shoulder
//! back to the elbow, forwards to the wrist at the breast and back along the wing's
//! lower edge; and where a place on it is, lying on the body.

use bevy::prelude::*;
use shared::body::{Layout, Side};

use super::super::trunk::Axes;
use super::super::{Skin, skin};
use super::kinds::{Kind, Wing};
use crate::common::rig::WingBone;

/// Places on a folded wing: how far along the body, in the back's length from the hips,
/// and how far round it from the back, in degrees.
pub(super) struct Places {
    pub(super) shoulder: Vec2,
    pub(super) elbow: Vec2,
    pub(super) wrist: Vec2,
    pub(super) hand: Vec2,
    /// Where the longest feathers end.
    pub(super) tip: Vec2,
}

impl Places {
    pub(super) fn of(wing: &Wing) -> Self {
        let elbow = 0.78 - 0.4 * wing.arm;
        let wrist = elbow + 0.52 * wing.arm;
        Places {
            shoulder: Vec2::new(0.78, 32.0),
            elbow: Vec2::new(elbow, 38.0),
            wrist: Vec2::new(wrist, 88.0),
            hand: Vec2::new(wrist - 0.48 * wing.arm, 104.0),
            tip: Vec2::new(wing.tip, 60.0),
        }
    }
}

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
            trunk: Skin::of_trunk(layout).filter(|_| skin::flies(layout)),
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
    /// Which pair it is of, from the front.
    pub(in crate::item_art) pair: usize,
    pub(in crate::item_art) from: Vec3,
    pub(in crate::item_art) to: Vec3,
}

/// Both of a bird's folded wings' joints, each after the one it hangs from.
pub(in crate::item_art::body) fn wing_joints(layout: &Layout) -> Vec<WingJoint> {
    let flank = Flank::of(layout);
    let places = Places::of(&Kind::of(layout).wing);
    let [shoulder, elbow, wrist, hand] =
        [places.shoulder, places.elbow, places.wrist, places.hand].map(|at| flank.on(at, 0.0).0);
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
                pair: 0,
                from: on(from),
                to: on(to),
            })
        })
        .collect()
}
