//! How a wing its body walks on (`Wings::Walked`) lies folded: the arm and forearm are a
//! foreleg's, down to the wrist by the ground, and the fingers go up and back from there
//! along the side, over the hind leg, with the skin of the body's side behind the elbow.

use bevy::prelude::*;
use shared::body::{Layout, Role, Side};

use super::super::{Skin, point};
use super::fold::{BODY, FINGER, FINGERS, Fold, INNER, on_trunk};

/// Which way the first finger and the fold at the elbow lie: out from the body, up and
/// forwards; and how much further up each finger lies than the one before.
const FINGER_LIES: Vec3 = Vec3::new(0.1, 0.4, -0.9);
const INNER_LIES: Vec3 = Vec3::new(-0.05, 0.1, -0.99);
const OVER: f32 = 0.09;
/// Where the skin leaves the body, by the shoulder and by the hips (`on_trunk`).
const FROM: Vec2 = Vec2::new(0.9, 66.0);
const TO: Vec2 = Vec2::new(-0.02, 72.0);

/// The one on the left.
pub(super) fn fold(layout: &Layout, trunk: &Skin, reach: f32) -> Option<Fold> {
    let leg = layout.limb(Role::Foreleg, Side::Left)?;
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let [shoulder, elbow, wrist, ..] = joints[..] else {
        return None;
    };
    let mut fingers = [wrist; FINGERS];
    for (nth, end) in fingers.iter_mut().enumerate() {
        let way = FINGER_LIES + Vec3::Y * OVER * nth as f32;
        *end += way.normalize() * reach * FINGER[nth];
    }
    let mut body = [shoulder; BODY];
    for (at, place) in body.iter_mut().enumerate().skip(1) {
        let share = at as f32 / (BODY - 1) as f32;
        *place = on_trunk(layout, trunk, FROM.lerp(TO, share).to_array());
    }
    Some(Fold {
        pair: 0,
        reach,
        shoulder,
        elbow,
        wrist,
        fingers,
        inner: elbow + INNER_LIES.normalize() * reach * INNER,
        body,
    })
}
