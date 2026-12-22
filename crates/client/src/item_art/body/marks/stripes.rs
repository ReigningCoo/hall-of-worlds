//! Stripes round a body: a brindle cow's broad ones, a tiger's narrower and closer.

use bevy::prelude::*;
use shared::body::{Feet, MAX_BONES};

use super::{Body, BodyPart, noise, trunk};

/// How far apart a brindle's stripes are, as a share of a patch, how much of
/// that each stripe takes, and how far apart its bends are.
const BRINDLE: (f32, f32, f32) = (0.4, 0.4, 0.5);
/// The same for a hunter's, down the back and the legs.
const HUNTER: (f32, f32, f32) = (0.32, 0.42, 0.62);
/// How much of its width a hunter's stripe loses on the way down to the belly.
const TAPER: f32 = 0.5;

impl Body<'_> {
    /// Whether a point is in a brindle's or a tiger's stripes: wavy bands across the
    /// trunk and neck from front to back, and round the legs from top to bottom, never
    /// on the head.
    pub(super) fn striped(&self, part: u32, at: Vec3) -> bool {
        let part = part % BodyPart::UPPER;
        if part == BodyPart::HEAD {
            return false;
        }
        let hunter = self.is_animal() && self.layout.parts.feet == Feet::Digitigrade;
        let (apart, mut wide, bend) = if hunter { HUNTER } else { BRINDLE };
        if hunter && part == BodyPart::TRUNK {
            let down = (trunk::underside(self.layout, at) + 1.0) / 2.0;
            wide *= 1.0 - TAPER * down.clamp(0.0, 1.0);
        }
        let along = match part {
            ..=BodyPart::NECK => at.z,
            // A hunter's slant over the shoulders and haunches, from the ribs' to the legs'.
            _ if hunter && ((part - 3) as usize).is_multiple_of(MAX_BONES) => (at.z + at.y) * 0.7,
            _ => at.y,
        };
        let wave = noise(at / (self.patch * bend), 7) - 0.5;
        (along / (self.patch * apart) + wave * 1.4).rem_euclid(1.0) < wide
    }
}
