//! A foot coming down (sound effects plan PR 4): `animation` tells of each
//! walking leg touching the ground, for the player and everyone seen, so
//! footsteps are heard in time with the feet.

use bevy::prelude::*;

/// A walking leg of `owner`'s model (the player's entity or an `Other`'s)
/// touched the ground this frame.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footfall {
    pub owner: Entity,
}
