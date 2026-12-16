//! `TanHide`: a hide as the Vat takes it: its animal, how it is cured, its
//! weight and quality (worse as it decays); and when a raw hide has rotted.

use crate::butchery::Piece;
use crate::item::{Item, Quality};
use crate::livestock::{Carcass, Cure};

/// A hide taken from a corpse (`butchery`), as tanning sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TanHide {
    /// The animal's key (`livestock::Carcass::of_key`).
    pub animal: String,
    /// Leather (scraped) or a pelt (furry: may keep its hair).
    pub cure: Cure,
    pub grams: u32,
    /// None counts as Common.
    pub quality: Quality,
}

impl TanHide {
    /// The hide this item is, if it is one from an animal with a hide: a
    /// stack's top, the one that goes in.
    pub fn of(item: &Item) -> Option<Self> {
        let item = item.top();
        let form = item.butchered()?;
        if form.piece != Piece::Hide {
            return None;
        }
        let cure = Carcass::of_key(&form.animal)?.hide?.cure;
        Some(Self {
            animal: form.animal.clone(),
            cure,
            grams: form.grams,
            // A decaying hide tans as a poorer one (`Item::material_quality`).
            quality: item.material_quality().unwrap_or_default(),
        })
    }
}

/// Whether the hide `item` has rotted: its decay clock (`shared::
/// durability`, `livestock::HIDE_ROTS_AFTER_SECONDS` of playtime carried or
/// real time on the ground, salting stopping it) has run out. The server
/// turns one at 0% into Waste as it keeps the clock; this catches one not
/// yet settled. A stack's top, the one that goes in.
pub fn rotten(item: &Item) -> bool {
    item.top().condition.is_broken()
}
