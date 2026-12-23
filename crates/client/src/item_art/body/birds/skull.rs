//! A bird's head outline: its layout's, shaped as its kind's skull is. What lies on its
//! head (its beak, eyes, comb and markings) goes by it.

use shared::body::{HeadShape, Layout};

use super::super::skin;
use super::kinds::Kind;

/// The outline of a head with one, a bird's as its kind's.
pub(in crate::item_art) fn head_shape(layout: &Layout) -> Option<HeadShape> {
    let mut shape = layout.head.shape?;
    if !skin::is_bird(layout) {
        return Some(shape);
    }
    let [wide, tall, brow] = Kind::of(layout).body.skull;
    let rings = skin::skull_rings(&shape);
    for (at, ring) in shape.rings[..rings].iter_mut().enumerate() {
        // Fuller towards the beak.
        let front = (at as f32 / (rings - 1) as f32 - 0.5).max(0.0) * 2.0;
        let full = 1.0 + (brow - 1.0) * front;
        let grown = |value: i32, by: f32| (value as f32 * by).round() as i32;
        ring.half = grown(ring.half, wide * full);
        ring.back = grown(ring.back, tall * (1.0 + (full - 1.0) * 0.5));
    }
    Some(shape)
}
