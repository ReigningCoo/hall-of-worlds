//! Whom a wyrm throws its coils round: whoever stands nearest before it.

use bevy::prelude::*;

use crate::view3d::MODEL_SCALE;

/// How far off they may stand, in millimetres, and how far to its side (radians).
const REACHES: f32 = 5500.0;
const ASIDE: f32 = 0.8;

/// Where the nearest of `others` (their places in the world) stands from a wyrm at `at`
/// facing `angle`, in its model's own millimetres.
pub(in crate::animation) fn before(
    (at, angle): (Vec3, f32),
    others: impl Iterator<Item = Vec3>,
) -> Option<Vec3> {
    let turned = Quat::from_rotation_y(-angle);
    others
        .map(|other| (turned * (other - at) / MODEL_SCALE).with_y(0.0))
        .filter(|from| from.length() < REACHES && from.x.atan2(from.z).abs() < ASIDE)
        // Not itself.
        .filter(|from| from.length() > 1.0)
        .min_by(|a, b| a.length().total_cmp(&b.length()))
}
