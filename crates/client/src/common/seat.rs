//! Seats as everyone draws and uses them: which furniture is sat on, and how
//! high its top is, as a share of a cell (`dungeon_map` draws chairs and
//! benches to it; `animation` sits creatures on them).

use shared::furniture::Furniture;

/// How high a seat's top is, as a share of a level's cell.
pub const SEAT_TOP_SHARE: f32 = 0.23;

/// Whether this is sat on: a chair or a bench (booths' settles are benches).
pub fn is_seat(furniture: Furniture) -> bool {
    matches!(furniture, Furniture::Chair { .. } | Furniture::Bench { .. })
}
