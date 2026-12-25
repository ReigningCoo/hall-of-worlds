//! What lays a soft dark patch on the ground under itself.

use bevy::prelude::*;

/// On the root of something standing on a level's ground: it is drawn with a
/// soft dark patch under it, whatever the light, so it doesn't look as if it
/// floats (`dungeon_map`'s `ground_shade`, which follows its `Transform`).
/// Only for what the player may see: the patch shows where the ground is in
/// sight. Sizes are in world units.
#[derive(Component, Clone, Debug, PartialEq)]
pub enum GroundShade {
    /// A trunk (its radius) under a crown (its reach): small and dark at the
    /// foot, wide and faint under the crown.
    Tree { trunk: f32, crown: f32 },
    /// Something round standing on the ground: a bag, a fire.
    Round { radius: f32 },
    /// Low plants, as wide as their mesh.
    Leaves(Handle<Mesh>),
    /// Something square standing on the ground, as wide as its mesh (turned
    /// by quarter turns).
    Block(Handle<Mesh>),
    /// Burn marks round something, streaking outwards as far as `reach`:
    /// `dark` from 0 to 1.
    Burn { reach: f32, dark: f32 },
}
