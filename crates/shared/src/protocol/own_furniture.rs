//! Players' own furniture in The Way Inn (woodwork plan PR 6): putting a
//! piece down in their own room, and taking back one they put there
//! (`BenchAsk::Own`). Answered with `Inventory` and the room's cells as
//! they change; refusals are only logged, as the client checks first by the
//! same rule (`inn::may_place`).

use serde::{Deserialize, Serialize};

use crate::door::Side;
use crate::id::Id;

/// About furniture in the player's own room.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FurnitureAsk {
    /// Put the furniture item `item` (carried, or lying in reach) down with
    /// its north-west cell at `at`, facing `facing`.
    Place {
        item: Id,
        at: (i64, i64),
        facing: Side,
    },
    /// Take back the piece covering `at` that this character put down, with
    /// nothing on it or in it, into what is carried (or onto the ground).
    Lift { at: (i64, i64) },
}
