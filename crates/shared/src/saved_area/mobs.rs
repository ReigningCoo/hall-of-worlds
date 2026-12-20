//! A mob in a Saved Area: as it would spawn, where it stands, and what of
//! its record is worth keeping.

use serde::{Deserialize, Serialize};

use crate::item::{Inventory, Item};
use crate::mob::Spawn;
use crate::spot::Spot;

/// One mob: its spawn (kind, looks, attributes, gear rolled; its `position`
/// the cell it starts on), the spot it stood on when captured, and what it
/// carried and wore then. A hand-written one may give only
/// `spawn: (kind: Wolf, position: (3, 4))`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AreaMob {
    pub spawn: Spawn,
    /// Where it stands, in units; the middle of `spawn.position` if none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot: Option<Spot>,
    /// What it has picked up and carries.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub carried: Vec<Item>,
    /// What it wears and carries, once rolled: its own from then on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gear: Option<Inventory>,
}

impl AreaMob {
    /// Where it stands.
    pub fn spot(&self) -> Spot {
        self.spot
            .unwrap_or_else(|| Spot::middle_of(self.spawn.position))
    }
}
