//! Turns for limbs and the trunk, in words a move is written in. A limb hangs
//! down at rest (the model's front is +z, its left +x): `aim` points it by how
//! far it is raised from hanging and how far it swings round to its own side.

use bevy::prelude::*;
use shared::body::Side;

/// +1 on the left, −1 on the right: the way a side's outwards is along x.
pub(in crate::animation) fn sign(side: Side) -> f32 {
    match side {
        Side::Left => 1.0,
        _ => -1.0,
    }
}

/// A hanging limb raised `pitch` radians forwards from hanging (π/2 straight
/// ahead, π straight up), then swung `out` radians round towards its own side
/// (negative across the body).
pub(in crate::animation) fn aim(side: Side, pitch: f32, out: f32) -> Quat {
    Quat::from_rotation_y(out * sign(side)) * Quat::from_rotation_x(-pitch)
}

/// An elbow (or a foreleg's knee) bent forwards by `bend` radians.
pub(in crate::animation) fn fold(bend: f32) -> Quat {
    Quat::from_rotation_x(-bend)
}

/// A leg's knee bent back by `bend` radians.
pub(in crate::animation) fn knee(bend: f32) -> Quat {
    Quat::from_rotation_x(bend)
}

/// The trunk turned so the `side` shoulder comes forwards by `twist` radians
/// (back when negative), and leaning forwards by `lean`.
pub(in crate::animation) fn trunk(side: Side, twist: f32, lean: f32) -> Quat {
    Quat::from_rotation_y(-twist * sign(side)) * Quat::from_rotation_x(lean)
}

#[cfg(test)]
mod tests;
