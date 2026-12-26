//! How a wing lies folded: from the shoulder back along the body to the elbow, forwards to
//! the wrist, raised over the shoulder, and the fingers back from there past the hips,
//! each a little over the one before; and the line down the body's side its skin hangs
//! from. That is how a wing folds down against a side, its front edge lowest.

use bevy::prelude::*;
use shared::body::{Layout, RINGS, Side, Wings};

use super::super::Skin;
use super::super::birds::WingJoint;
use super::super::trunk::{Axes, middle_of, ring_at};
use crate::common::rig::WingBone;

pub(super) const FINGERS: usize = 4;

/// How long its bones and its innermost fold are, in hundredths of its reach open.
const ARM: f32 = 0.2;
const FOREARM: f32 = 0.29;
pub(super) const FINGER: [f32; FINGERS] = [0.54, 0.52, 0.47, 0.41];
pub(super) const INNER: f32 = 0.35;

/// Which way each lies: out from the body, up and forwards.
const ARM_LIES: Vec3 = Vec3::new(0.3, -0.04, -0.9);
const FOREARM_LIES: Vec3 = Vec3::new(0.02, 0.42, 0.9);
const INNER_LIES: Vec3 = Vec3::new(0.0, -0.2, -0.96);
const FINGER_LIES: Vec3 = Vec3::new(-0.05, -0.34, -0.94);
/// How much further up each finger lies than the one before.
const OVER: f32 = 0.07;

/// Where a pair stands: its shoulders and where its skin leaves the body, as shares of
/// the way from the hips to the shoulders, and how far round from the top of the back in
/// degrees; and how long and how raised it is against the only pair's.
struct Stand {
    shoulder: [f32; 2],
    leaves: [f32; 2],
    long: f32,
    raised: f32,
}

const ONLY: Stand = Stand {
    shoulder: [0.9, 40.0],
    leaves: [-0.02, 26.0],
    long: 1.0,
    raised: 1.0,
};
const PAIRS: [Stand; 2] = [
    Stand {
        shoulder: [0.96, 38.0],
        leaves: [0.5, 26.0],
        long: 1.0,
        raised: 1.0,
    },
    Stand {
        shoulder: [0.44, 44.0],
        leaves: [-0.06, 30.0],
        long: 0.86,
        raised: 0.45,
    },
];

/// One wing on the left, folded.
pub(super) struct Fold {
    pub(super) pair: usize,
    /// How far it reaches open.
    pub(super) reach: f32,
    pub(super) shoulder: Vec3,
    pub(super) elbow: Vec3,
    pub(super) wrist: Vec3,
    /// The ends of the fingers, the longest and foremost first, and of its innermost
    /// fold, which hangs from the elbow.
    pub(super) fingers: [Vec3; FINGERS],
    pub(super) inner: Vec3,
    /// Places down the body's side from the shoulder to where the skin leaves it.
    pub(super) body: [Vec3; BODY],
}

pub(super) const BODY: usize = 5;

impl Fold {
    /// The place this share of the way down the body's side.
    pub(super) fn on_body(&self, share: f32) -> Vec3 {
        let along = share.clamp(0.0, 1.0) * (BODY - 1) as f32;
        let from = (along as usize).min(BODY - 2);
        self.body[from].lerp(self.body[from + 1], along - from as f32)
    }
}

/// Every pair's, the foremost first.
pub(super) fn folds(layout: &Layout) -> Vec<Fold> {
    let pairs = layout.parts.wings.fingered();
    let reach = layout.parts.wing as f32;
    let Some(trunk) = Skin::of_trunk(layout).filter(|_| pairs > 0 && reach > 0.0) else {
        return Vec::new();
    };
    if layout.parts.wings == Wings::Walked {
        return super::walked::fold(layout, &trunk, reach)
            .into_iter()
            .collect();
    }
    let stands = if pairs == 1 {
        std::slice::from_ref(&ONLY)
    } else {
        &PAIRS[..]
    };
    (stands.iter().enumerate())
        .map(|(pair, stand)| folded(layout, &trunk, (pair, stand), reach * stand.long))
        .collect()
}

/// Where the skin of the body is this far along it from the hips, as a share of the way to
/// the shoulders, and this far round from the top of the back, in degrees.
pub(super) fn on_trunk(layout: &Layout, trunk: &Skin, [along, round]: [f32; 2]) -> Vec3 {
    let (axes, rings) = (Axes::of(layout), &layout.spine.rings);
    let long = layout.spine.shoulders as f32;
    let last = rings[RINGS - 1].along as f32;
    let middle = middle_of(&axes, &ring_at(rings, (along * long).min(last)));
    let (sin, cos) = round.to_radians().sin_cos();
    let way = Vec3::X * sin - axes.front * cos;
    middle + way * trunk.leaves(middle, way, long)
}

fn folded(layout: &Layout, trunk: &Skin, (pair, stand): (usize, &Stand), reach: f32) -> Fold {
    let on = |place: [f32; 2]| on_trunk(layout, trunk, place);
    let raised = |way: Vec3| Vec3::new(way.x, way.y * stand.raised, way.z).normalize();
    let shoulder = on(stand.shoulder);
    let elbow = shoulder + raised(ARM_LIES) * reach * ARM;
    let wrist = elbow + raised(FOREARM_LIES) * reach * FOREARM;
    let mut fingers = [wrist; FINGERS];
    for (nth, end) in fingers.iter_mut().enumerate() {
        let way = raised(FINGER_LIES) + Vec3::Y * OVER * stand.raised * nth as f32;
        *end += way.normalize() * reach * FINGER[nth];
    }
    let (from, to) = (Vec2::from(stand.shoulder), Vec2::from(stand.leaves));
    let mut body = [shoulder; BODY];
    for (at, place) in body.iter_mut().enumerate().skip(1) {
        *place = on(from.lerp(to, at as f32 / (BODY - 1) as f32).to_array());
    }
    Fold {
        pair,
        reach,
        shoulder,
        elbow,
        wrist,
        fingers,
        inner: elbow + INNER_LIES.normalize() * reach * INNER,
        body,
    }
}

/// Every folded wing's joints, each after the one it hangs from; not a walked wing's arm
/// and forearm, which are its legs'.
pub(in crate::item_art::body) fn wing_joints(layout: &Layout) -> Vec<WingJoint> {
    let mut joints = Vec::new();
    for fold in folds(layout) {
        let arm = Some(WingBone::Arm);
        let mut bones = match layout.parts.wings {
            Wings::Walked => Vec::new(),
            _ => vec![
                (WingBone::Arm, None, fold.shoulder, fold.elbow),
                (WingBone::Forearm, arm, fold.elbow, fold.wrist),
            ],
        };
        bones.push((WingBone::Inner, arm, fold.elbow, fold.inner));
        bones.extend(fold.fingers.iter().enumerate().map(|(nth, end)| {
            let finger = WingBone::Finger(nth as u8);
            (finger, Some(WingBone::Forearm), fold.wrist, *end)
        }));
        for side in Side::BOTH {
            let over = |at: Vec3| at.with_x(at.x * side.sign() as f32);
            joints.extend(bones.iter().map(|&(bone, on, from, to)| WingJoint {
                side,
                bone,
                on,
                pair: fold.pair,
                from: over(from),
                to: over(to),
            }));
        }
    }
    joints
}
