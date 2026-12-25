//! What a place on the level a menu is about is, beyond its cell: the
//! building whose door it is, the piece of furniture, the way it leads.

use shared::furniture::Piece;
use shared::id::Id;

/// What `dungeon_map` found at the point, for the modules acting on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FabPart {
    /// Nothing more than its cell.
    #[default]
    None,
    /// A town building's door, by its `BuildingLook::id`.
    Building(u16),
    /// A piece of furniture with places (a bench, rack, fireplace, chest).
    Piece(Piece),
    /// The Astrolabe in The Way Inn: Use (`astrolabe`).
    Astrolabe,
    /// Stairs, up or down.
    Stairs { up: bool },
    /// One of the Hall's gates.
    Gate,
    /// A hidden way into The Way Inn, by the tile in front of it.
    InnWay((i64, i64)),
    /// One of the player's own map marks on the world map, by its id.
    Mark(Id),
}
