//! What a character remembers of a level's bags, doors and traps.

use serde::{Deserialize, Serialize};
use shared::ground::Load;
use shared::id::Id;
use shared::trap::{TrapAt, TrapPiece};
use std::collections::BTreeMap;

use super::spot_map::SpotMap;

/// The bags a character remembers on a level, by where each is in units.
pub type RememberedBags = SpotMap<Load>;

/// The doors a character remembers on a level, by cell, as they last saw them.
pub type RememberedDoors = BTreeMap<(i64, i64), shared::door::Swing>;

/// The traps a character knows on a level (traps plan PR 5), by id.
pub type KnownTraps = BTreeMap<Id, RememberedTrap>;

/// A trap a character knows: where it is on its level (the site's own cells),
/// and its kind once identified (`None` while only found).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RememberedTrap {
    pub at: TrapAt,
    pub piece: Option<TrapPiece>,
    /// Whether its safety has been found (Detect Traps, traps plan PR 6).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub safety: bool,
}

/// A trap a character has set (traps plan PR 6): the site level it is kept
/// on, its id and when it goes (real seconds), counted against
/// `shared::trap::MOST_OWN_TRAPS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTrap {
    pub site: super::SiteId,
    pub index: u32,
    pub id: Id,
    pub expires: u64,
}
