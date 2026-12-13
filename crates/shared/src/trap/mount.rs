//! `Mount`: where a trap is set.

use serde::{Deserialize, Serialize};

/// Where a device is set: on the ground (a cell), on a wall (shooting from a
/// point on it, set off from a cell in front), on a door or on a chest (set
/// off on opening or unlocking it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mount {
    Ground,
    Wall,
    Door,
    Chest,
}

impl Mount {
    /// A door or a chest: set off by opening or unlocking it.
    pub const fn is_opened(self) -> bool {
        matches!(self, Self::Door | Self::Chest)
    }
}
