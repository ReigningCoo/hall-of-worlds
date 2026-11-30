//! Shots and throws in flight (ranged weapons plan PR 5): for
//! `ServerMessage::Shot`, told to every player on the level they fly on, so
//! each client can draw what flies and where it stops.

use serde::{Deserialize, Serialize};

use crate::id::Id;
use crate::item::Item;
use crate::ranged::Flight;
use crate::spot::Spot;

/// One shot: who loosed it, and its number among theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShotId {
    pub shooter: Id,
    pub number: u32,
}

/// What became of a shot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ShotNews {
    /// Loosed just now along `flight` (`Flight::along_after` says where it is
    /// as time goes on): `item` is what flies (an arrow, a thrown club), to
    /// draw. It stops at the flight's end unless it meets someone first.
    Flying {
        id: ShotId,
        flight: Flight,
        item: Box<Item>,
    },
    /// It stopped at `at`: in or by `on`, whoever it met, or at its end.
    /// `left` says whether anything is left of it to pick up or recover
    /// (clay shatters).
    Landed {
        id: ShotId,
        at: Spot,
        on: Option<Id>,
        left: bool,
    },
    /// A net or lasso (ranged weapons plan PR 7) caught `on` and holds them,
    /// to be drawn on them until it is pulled back (`Flying` again, along
    /// its line) or left lying (`Landed`).
    Holds { id: ShotId, on: Id },
}
