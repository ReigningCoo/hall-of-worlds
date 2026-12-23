//! A hand's own directions, which every part of it is built along.

use bevy::prelude::*;
use shared::armour::hands::Hand;

use super::Grip;

/// How far a hand holding something upright is turned forwards at the wrist.
const TURNED_UP: f32 = 1.05;

/// Down to the fingertips, out of the back of the hand, and forwards to the thumb's
/// side.
pub(in crate::item_art) struct Axes {
    pub(in crate::item_art) wrist: Vec3,
    pub(in crate::item_art) down: Vec3,
    pub(in crate::item_art) out: Vec3,
    pub(in crate::item_art) forward: Vec3,
}

impl Axes {
    /// Going on straight from the forearm.
    pub(in crate::item_art) fn of(hand: &Hand) -> Self {
        let point = |mm: [i32; 3]| Vec3::new(mm[0] as f32, mm[1] as f32, mm[2] as f32);
        let wrist = point(hand.wrist);
        let down = (point(hand.tip) - wrist).normalize_or(Vec3::NEG_Y);
        let side = Vec3::X * hand.side.sign() as f32;
        let out = (side - down * side.dot(down)).normalize_or(side);
        let forward = (Vec3::Z - down * Vec3::Z.dot(down) - out * Vec3::Z.dot(out)).normalize();
        Self {
            wrist,
            down,
            out,
            forward,
        }
    }

    /// The same turned at the wrist as this grip turns it.
    pub(in crate::item_art) fn gripping(hand: &Hand, grip: Grip) -> Self {
        let straight = Self::of(hand);
        if grip != Grip::Upright {
            return straight;
        }
        let (sin, cos) = TURNED_UP.sin_cos();
        Self {
            down: straight.down * cos + straight.forward * sin,
            forward: straight.forward * cos - straight.down * sin,
            ..straight
        }
    }

    /// So far down from the wrist, out from the hand's middle, and forwards.
    pub(in crate::item_art) fn at(&self, down: f32, out: f32, forward: f32) -> Vec3 {
        self.wrist + self.down * down + self.out * out + self.forward * forward
    }
}

/// The ways square to a line in the hand: out of its back (a curled finger's knuckles)
/// and forwards.
pub(in crate::item_art) fn across(along: Vec3, axes: &Axes) -> (Vec3, Vec3) {
    let forward = (axes.forward - along * axes.forward.dot(along)).normalize_or(axes.forward);
    let turn = axes.down.cross(axes.forward).dot(axes.out).signum();
    (along.cross(forward).normalize_or(axes.out) * turn, forward)
}
