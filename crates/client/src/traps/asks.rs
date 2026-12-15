//! What other modules tell this one: Disarm Trap or Set Trap used
//! (`abilities`), a cell chosen on the map while choosing for them, and a
//! safety clicked or tapped (`dungeon_map`).

use bevy::prelude::*;
use shared::ability::Ability;

/// Disarm Trap or Set Trap used from the bar, its key or the Abilities page.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseTrapAbility(pub Ability);

/// Whether the player is choosing a cell on the map for a trap (which trap
/// to disarm, or where to set one): the next left click or tap on the map
/// is `TrapPicked` rather than travel. Esc, moving or using the ability
/// again stops it.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrapAim(pub bool);

/// The cell of the player's level clicked or tapped while `TrapAim` is on.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrapPicked {
    pub x: i64,
    pub y: i64,
}

/// A known safety (a lever, hole or lock) clicked or tapped on the map, by
/// its cell; or with `part`, a puzzle's part (a lever's or wheel's wall
/// cell, a floor stone's own), to flip.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SafetyClicked {
    pub x: i64,
    pub y: i64,
    pub part: bool,
}
