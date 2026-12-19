//! The wedge hiding what is above the player towards the camera.

use bevy::prelude::*;

/// A wedge, seen from above, in which nothing of a surface is drawn: what is
/// on the floors above the player between them and the camera (owner's,
/// 2026-11-16). It reaches up and down without end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wedge {
    /// Its point (the player), in world `x` and `z`.
    pub at: Vec2,
    /// Which way it opens (towards the camera), of length 1.
    pub towards: Vec2,
    /// How wide it is, in degrees.
    pub degrees: f32,
}
