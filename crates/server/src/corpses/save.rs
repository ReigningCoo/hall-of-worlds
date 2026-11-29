//! `CorpseSave`: one corpse as a level's save keeps it.

use serde::{Deserialize, Serialize};
use shared::butchery::{CORPSE_LASTS_SECONDS, Corpse};
use shared::protocol::CorpseLook;

/// A corpse: what is left in it, how it looks lying there, and when it died.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CorpseSave {
    pub corpse: Corpse,
    pub look: CorpseLook,
    /// When it died, in seconds since 1970.
    pub died: u64,
}

impl CorpseSave {
    /// Whether it has gone by `now` (seconds since 1970): emptied, or lain
    /// its time.
    pub(crate) fn gone(&self, now: u64) -> bool {
        self.corpse.is_empty() || now >= self.died.saturating_add(CORPSE_LASTS_SECONDS)
    }
}
