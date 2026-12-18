//! A companion's Character panel (companions' home plan PR 8): which one is
//! open, whether its things may be changed now, and the stand-in ids its two
//! grids (what it wears and its pack) go by for `inventory`'s holding
//! (`StockCell`, `TakesGifts`), as a bench's do.

use bevy::prelude::*;
use shared::companion::GearPlace;
use shared::id::Id;

/// Far past the trade's stand-ins (`trading`), and a bench's (`benches`).
const WORN_MARK: u64 = u64::MAX - 10;
const PACK_MARK: u64 = u64::MAX - 11;

/// The companion whose Character panel is open, if any, and whether the
/// server says its things may be changed (in the player's own room at The
/// Way Inn, with it there; the server checks again).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TheirGear {
    pub who: Option<Id>,
    pub editable: bool,
}

impl TheirGear {
    /// What the open companion wears, as a grid's id.
    pub fn worn_id() -> Id {
        Id::stand_in(WORN_MARK)
    }

    /// What is in the open companion's pack, as a grid's id.
    pub fn pack_id() -> Id {
        Id::stand_in(PACK_MARK)
    }

    /// Which of the companion's grids `id` is, if it is one.
    pub fn place_of(id: Id) -> Option<GearPlace> {
        match id {
            id if id == Self::worn_id() => Some(GearPlace::Worn),
            id if id == Self::pack_id() => Some(GearPlace::Pack),
            _ => None,
        }
    }

    /// The companion open, while its things may be changed.
    pub fn changing(&self) -> Option<Id> {
        self.who.filter(|_| self.editable)
    }
}

/// Opens (or raises) a companion's Character panel: the menu of choices'
/// Character and the Companions panel's button.
#[derive(Message, Clone, Copy, Debug)]
pub struct OpenCompanionSheet(pub Id);
