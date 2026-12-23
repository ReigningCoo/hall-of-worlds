//! Linen over the crown of the head, its front edge above the brow.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::shape::{CLOTH, Cloth, ROUND};
use crate::item_art::armour::surface::{grid, ring_grid};
use crate::item_art::armour::{Model, Stuff, plate};

/// Where a cap's edge is on the forehead, as a share from the chin up.
const BROW: f32 = 0.67;

impl Cloth<'_> {
    /// Cloth over the head from `top` (a share of the way from the chin to the crown,
    /// 1 at the crown) down to `bottom`, `off` the head: right round it when `face` is
    /// 0, or leaving the face open that far either side of the front.
    pub fn head(
        &self,
        model: &mut Model,
        stuff: Stuff,
        (top, bottom): (f32, f32),
        off: f32,
        face: f32,
    ) {
        let around = self.around();
        let (chin, high) = (around.chin(), around.head_height());
        let surface = |u: f32, v: f32| {
            // Closer rows over the crown, where it turns quickest.
            let v = if top >= 1.0 { v.powf(1.7) } else { v };
            let angle = face + u * (TAU - 2.0 * face);
            let raised = if face > 0.0 {
                0.0
            } else {
                clear_of_eyes(angle, bottom)
            };
            let top = if top < 1.0 { top + raised } else { top };
            let share = Self::between(top, bottom + raised, v);
            let y = chin + high * share.min(0.9999);
            let point = around.head(angle, y, off);
            let middle = Vec3::new(0.0, chin + high / 2.0, 0.0);
            (point, (point - middle).normalize_or(Vec3::Y))
        };
        let points = if face > 0.0 {
            grid(&surface, 8, ROUND)
        } else {
            ring_grid(&surface, 8, ROUND)
        };
        plate(model.of(stuff), &points, CLOTH, face <= 0.0);
    }
}

/// How much further up the front of a cap that comes down to `to` is, this far round
/// from the front, to stay above the brow: both shares from the chin up.
pub(super) fn clear_of_eyes(angle: f32, to: f32) -> f32 {
    let ahead = ((angle.cos() + 0.1) / 0.5).clamp(0.0, 1.0);
    (BROW - to).max(0.0) * ahead * ahead * (3.0 - 2.0 * ahead)
}
