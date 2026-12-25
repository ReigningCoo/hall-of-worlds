//! Someone in bed: the player, woken at The Way Inn after dying (`vitals`
//! puts them there and has them get up; `animation` draws it).

use bevy::prelude::*;
use shared::furniture::Piece;

/// On the player while their model lies in `bed`, beside which they stand on
/// the map. `risen` is how far they have got up: 0 lying, 1 standing (when it
/// is taken off).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Abed {
    pub bed: Piece,
    pub risen: f32,
}

/// How high a bed's top is, blanket and all, as a share of a level's cell
/// (`dungeon_map` draws beds to it).
pub const BED_TOP_SHARE: f32 = 0.34;
