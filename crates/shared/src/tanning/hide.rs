//! `TanHide`: a hide as the Vat takes it: its animal, how it is cured, its
//! weight and quality; and when a raw hide has rotted.

use crate::butchery::Piece;
use crate::item::{Item, Quality};
use crate::livestock::{Carcass, Cure, HIDE_ROTS_AFTER_SECONDS};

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
    /// The hide this item is, if it is one from an animal with a hide.
    pub fn of(item: &Item) -> Option<Self> {
        let form = item.butchered()?;
        if form.piece != Piece::Hide {
            return None;
        }
        let cure = Carcass::of_key(&form.animal)?.hide?.cure;
        Some(Self {
            animal: form.animal.clone(),
            cure,
            grams: form.grams,
            quality: item.quality.unwrap_or_default(),
        })
    }
}

/// Whether a raw hide `seconds` old has rotted (`livestock::
/// HIDE_ROTS_AFTER_SECONDS`, 7 hours of its clock). Its clock is the
/// server's to keep (salting stops it).
pub fn hide_rotten(seconds: u64) -> bool {
    seconds >= HIDE_ROTS_AFTER_SECONDS
}
