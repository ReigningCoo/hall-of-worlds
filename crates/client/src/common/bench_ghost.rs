//! Debug: the crafting bench Create Crafting Bench would make, shown as a
//! ghost under the pointer while Bench Mode (`ClickMode::PlaceBench`) is on.

use bevy::prelude::*;
use shared::furniture::Piece;
use shared::inn::PlaceRefused;
use shared::protocol::DevBench;

/// What Create Crafting Bench's panel has set up (its piece's facing, size and
/// craft, and the tools), and where `dungeon_map` has it now: the piece's
/// north-west cell under the pointer, and whether the server would take it
/// there. The panel sends `order` as it is when a cell is clicked.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct BenchGhost {
    /// Set while Bench Mode is on; `None` otherwise.
    pub order: Option<DevBench>,
    /// Whether every cell of it is free floor, as the server checks
    /// (`shared::furniture::free_for_bench`, off stairs); `None` while the
    /// pointer isn't over the level, when no ghost is drawn.
    pub fits: Option<bool>,
}

/// A furniture item being put down in the player's own room (woodwork plan
/// PR 6, Place): the cell `dungeon_map` finds under the pointer, the piece
/// `place_furniture` makes of it there, and whether it may go there
/// (`shared::inn::may_place`), which `dungeon_map` draws as a ghost while
/// `ClickMode::PlaceOwn` is on.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct PlacingGhost {
    /// The floor cell under the pointer (or a dragging finger), none while
    /// it is over the interface or off the level.
    pub under: Option<(i64, i64)>,
    /// The piece as it would be put down there.
    pub piece: Option<Piece>,
    /// Whether it may go there, and if not, why.
    pub fits: Option<Result<(), PlaceRefused>>,
}
