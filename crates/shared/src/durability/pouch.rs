//! Holders that keep what is in them (owner, 2026-12-24): herbs in a Herb
//! Pouch rot more slowly the better it is, wherever the pouch is. Nothing
//! else that holds things slows decay.

use crate::id::Id;
use crate::item::{Holder, Inventory, Item, ItemKind, Quality};

/// How many times longer a herb lasts in a Herb Pouch of this quality: twice
/// in a Poor one, doubling with each quality above, and again where it is
/// `kept_cool`.
pub fn herb_pouch_times(quality: Option<Quality>, kept_cool: bool) -> u64 {
    let rank = quality.unwrap_or_default() as u32 - Quality::Poor as u32;
    2u64.pow(rank + 1 + u32::from(kept_cool))
}

/// How many times longer `item` lasts for lying in `holder`.
pub fn kept_times(holder: &Item, item: &Item) -> u64 {
    match (holder.kind, item.kind) {
        // Nothing keeps a pouch cool yet: an enchantment is to.
        (ItemKind::HerbPouch, ItemKind::Herb) => herb_pouch_times(holder.quality, false),
        _ => 1,
    }
}

impl Inventory {
    /// How many times longer the item with this id lasts for what it is
    /// carried in: 1 if in nothing that keeps it, or not carried.
    pub fn kept_times_of(&self, id: Id) -> u64 {
        let Some((Holder::Inside(holder), placed)) = self.placed(id) else {
            return 1;
        };
        self.find(holder)
            .map_or(1, |holder| kept_times(holder, &placed.item))
    }
}
