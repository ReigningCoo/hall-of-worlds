//! Stairs just taken, told to the mobs of the level left (`Population::saw_stairs_taken`).

use shared::id::Id;

use crate::storage::SiteId;

/// Someone has taken stairs: mobs after them that saw will follow.
pub(crate) struct StairsTaken {
    pub who: Id,
    pub site: SiteId,
    pub from_level: u32,
    pub stairs: (i64, i64),
    pub to_level: u32,
    pub arrives: (i64, i64),
}
