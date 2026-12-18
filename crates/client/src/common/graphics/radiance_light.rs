//! The light radiance cascades worked out, for the views to draw with.

use bevy::prelude::*;

/// The light texture the `radiance` module keeps over the sight mask's area
/// (`dungeon_map::MaskArea`), while Graphics › Lighting is Radiance and it is
/// drawing; `None` otherwise, and floors take the cell light. Changes only
/// when switched.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct RadianceLight(pub Option<Handle<Image>>);
