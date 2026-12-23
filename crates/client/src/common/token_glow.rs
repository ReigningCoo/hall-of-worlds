//! Looks laid over a creature's model: a glow round it in a colour, a quest boss's
//! tier (owner), drawn behind the black outline; and a void creature's skin. Set by
//! `entities` (and `butcher` for bodies), drawn by `view3d`.

use bevy::prelude::*;

/// Its owner's model glows in this colour (sRGB bytes).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TokenGlow(pub [u8; 3]);

/// Its owner's model is drawn as a void creature's (`shared::mob::EntityLook::void`):
/// jet black with a faint skin of stars.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VoidSkin;
