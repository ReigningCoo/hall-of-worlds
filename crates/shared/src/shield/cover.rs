//! How much of a body's front a shield's face covers, for stopping missiles
//! (shields plan PR 4).

use super::ShieldForm;
use crate::body::Frame;
use crate::creature::Size;

/// The most a shield covers, per mille: something always gets round it.
pub const MOST_COVER: u32 = 950;

impl ShieldForm {
    /// The share of this body's front its face covers, per mille, made at
    /// `size`: its face against the bearer's height × the width across the
    /// shoulders and arms, at the bearer's own size. A buckler covers little,
    /// a 90 cm round shield about three quarters of a person, a pavise most
    /// of one.
    pub fn cover(&self, size: Size, bearer: (&Frame, Size)) -> u32 {
        cover_of(self.face_cm2(), size, bearer)
    }
}

/// The share of this body's front, per mille, a face of `face_cm2` made at
/// `size` covers (`ShieldForm::cover`): for a held shield known only by its
/// face (`combat::HeldShield`). Every people's frame is measured as if
/// Medium, so the bearer's size scales it as the shield's does its face.
pub fn cover_of(face_cm2: u32, size: Size, (frame, bearer): (&Frame, Size)) -> u32 {
    let scaled = |area: u64, size: Size| {
        let quarters = u64::from(size.quarters());
        area * quarters * quarters / 16
    };
    let face_mm2 = scaled(u64::from(face_cm2) * 100, size);
    let across = 2 * (frame.shoulder_half + frame.upper_arm).max(1);
    let front_mm2 =
        u64::from(frame.height.max(1).unsigned_abs()) * u64::from(across.unsigned_abs());
    let front_mm2 = scaled(front_mm2, bearer).max(1);
    (face_mm2 * 1000 / front_mm2).min(u64::from(MOST_COVER)) as u32
}
