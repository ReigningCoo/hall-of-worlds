//! `Soaking`: a hide in a Tannery's Vat, until it is ready on world time,
//! then the leather it gives: pieces of stock no heavier than a piece may be.

use serde::{Deserialize, Serialize};

use super::TanChecked;
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::material::Material;
use crate::stock::{Stock, StockForm, new_item};

/// A hide soaking, as the server keeps it in a Vat.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Soaking {
    /// The animal's key, the leather's source.
    pub animal: String,
    pub tannage: Material,
    /// What the leather will weigh, in grams.
    pub grams: u32,
    /// Rolled when it went in (`rolled`); none when the hide is spoilt, and
    /// it gives nothing.
    pub quality: Option<Quality>,
    /// The world's game minute it is ready.
    pub ready: u64,
}

impl Soaking {
    /// A checked tanning put in at game minute `now`, at `quality` (none:
    /// spoilt).
    pub fn start(checked: &TanChecked, quality: Option<Quality>, now: u64) -> Self {
        Self {
            animal: checked.hide.animal.clone(),
            tannage: checked.tannage,
            grams: checked.grams,
            quality,
            ready: now + checked.wait,
        }
    }

    /// Whether it is ready at game minute `now`.
    pub fn is_ready(&self, now: u64) -> bool {
        now >= self.ready
    }

    /// Game minutes left at `now`.
    pub fn minutes_left(&self, now: u64) -> u64 {
        self.ready.saturating_sub(now)
    }

    /// The leather it gives, in pieces of at most `Stock::most_grams`, all
    /// but the last as heavy as they may be; nothing when spoilt. Each piece's
    /// id from `new_id`.
    pub fn leather(&self, made_at: Option<MadeAt>, mut new_id: impl FnMut() -> Id) -> Vec<Item> {
        let Some(quality) = self.quality else {
            return Vec::new();
        };
        let most = Stock::Leather.most_grams();
        let mut left = self.grams;
        let mut pieces = Vec::new();
        while left > 0 {
            let grams = left.min(most);
            left -= grams;
            let form = StockForm {
                stock: Stock::Leather,
                material: self.tannage,
                source: Some(self.animal.clone()),
                weave: None,
                grams,
                wood: None,
                pattern: None,
                textile: None,
            };
            pieces.push(new_item(form, quality, new_id(), made_at));
        }
        pieces
    }
}
