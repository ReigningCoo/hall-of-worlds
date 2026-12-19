//! The light radiance cascades worked out, for the views to draw with.

use bevy::prelude::*;

/// What the `radiance` module offers the views over the sight mask's area
/// (`dungeon_map::MaskArea`), while Graphics › Lighting is Radiance and it is
/// drawing; `None` otherwise, and everything takes the cell light. Changes
/// only when switched or retuned.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct RadianceLight(pub Option<RadianceLit>);

/// Radiance's light, both ways a surface reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct RadianceLit {
    /// A texel per cascade 0 probe: the light from every way, for floors.
    pub light: Handle<Image>,
    /// Cascade 0's atlas: each probe a tile of its directions' light, for
    /// upright faces to take what comes towards them.
    pub rays: Handle<Image>,
    /// Cascade 0's tile of directions, its gain and the least light, as the
    /// gather applies them to `light`.
    pub tile: UVec2,
    pub gain: f32,
    pub least: f32,
}
