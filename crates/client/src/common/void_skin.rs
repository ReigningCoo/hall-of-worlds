//! A void creature's look (`shared::mob::EntityLook::void`): jet black with a
//! faint skin of stars, set by `entities` and `butcher`, drawn by `view3d`.

use bevy::prelude::*;

/// Its owner's model is drawn as a void creature's.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VoidSkin;
