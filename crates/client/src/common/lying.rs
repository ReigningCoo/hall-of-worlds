//! A model lying on its side rather than standing: a corpse (`butcher`), set
//! by its owner and drawn by `view3d`.

use bevy::prelude::*;

/// Its owner's `TokenModel` is drawn lying on its right side, its back
/// towards the way it faces' right, its length along its heading. In the
/// model's millimetres: `lift` raises it so its lowest point lies on the
/// ground, `shift` moves it sideways so it lies over its place, and `thick`
/// is how high it then reaches, for clicks.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    pub lift: f32,
    pub shift: f32,
    pub thick: f32,
}
