//! The line a neck follows from the trunk to the head: straight, or a camel's, which
//! leaves the breast level and turns up to the head. What lies on a neck (manes,
//! collars, markings) goes by it too.

use bevy::prelude::*;
use shared::body::{Layout, Toes};

use super::{point, trunk};

/// How far a camel's neck hangs below the straight line from end to end, as a share of
/// its length.
const HANGS: f32 = 0.29;
/// Where along it that is given.
const LOWEST: f32 = 0.4;
/// A neck held more upright than this, in degrees, is straight, as a llama's.
const UPRIGHT: i32 = 30;

pub(super) struct NeckCurve {
    pub(super) root: Vec3,
    pub(super) chin: Vec3,
    /// How far it hangs out of the straight line at `LOWEST`.
    hang: Vec3,
}

impl NeckCurve {
    pub(super) fn of(layout: &Layout) -> Self {
        let root = trunk::neck_root(layout);
        let chin = point(layout.chin());
        let hangs = layout.parts.toes == Toes::Pads && layout.neck.pitch > UPRIGHT;
        let share = if hangs { HANGS } else { 0.0 };
        let hang = under(chin - root) * (chin - root).length() * share;
        NeckCurve { root, chin, hang }
    }

    /// Whether it is anything but straight.
    pub(super) fn bends(&self) -> bool {
        self.hang != Vec3::ZERO
    }

    /// The middle of the neck this share of the way up it.
    pub(super) fn at(&self, share: f32) -> Vec3 {
        let bent = share * (1.0 - share) / (LOWEST * (1.0 - LOWEST));
        self.root.lerp(self.chin, share) + self.hang * bent
    }

    /// The way it goes there, towards the head, as long as the neck where straight.
    pub(super) fn along(&self, share: f32) -> Vec3 {
        let turn = (1.0 - 2.0 * share) / (LOWEST * (1.0 - LOWEST));
        self.chin - self.root + self.hang * turn
    }

    /// Out of its underside there: down where it reaches forwards.
    pub(super) fn under(&self, share: f32) -> Vec3 {
        under(self.along(share))
    }

    /// How far up it a point is, from its root (0) to the head (1).
    pub(super) fn share(&self, at: Vec3) -> f32 {
        let neck = self.chin - self.root;
        (at - self.root).dot(neck) / neck.length_squared().max(1.0)
    }
}

/// Square to a neck going this way, out of its underside.
fn under(along: Vec3) -> Vec3 {
    let along = along.normalize_or(Vec3::Y);
    Vec3::X.cross(along).normalize_or(Vec3::NEG_Y)
}
