//! Trades following what is carried (owner, 2026-12-17): once the inventory
//! changes (moved, stacked, sorted, used), what is sold or offered is kept on
//! what it was by `follow_shares`, and what has gone drops out, so a trade
//! never holds anything that isn't there.

use super::{Offer, Share, ShopTrade, Side, follow_shares};
use crate::item::Inventory;

impl ShopTrade {
    /// What is sold kept on what it was after what is carried changed from
    /// `before` to `after`: whether anything changed.
    pub fn follow(&mut self, before: &Inventory, after: &Inventory) -> bool {
        let followed = follow_shares(&self.selling, before, after);
        let selling: Vec<Share> = followed.into_iter().flatten().collect();
        let changed = selling != self.selling;
        self.selling = selling;
        changed
    }
}

impl Side {
    /// What is offered kept on what it was after what is carried changed
    /// from `before` to `after`, and what was put inside something else
    /// offered dropped (`drop_inside`): whether anything changed, which
    /// unlocks the side.
    pub fn follow(&mut self, before: &Inventory, after: &Inventory) -> bool {
        let shares: Vec<Share> = self.offers.iter().map(Offer::share).collect();
        let followed = follow_shares(&shares, before, after);
        let offers: Vec<Offer> = (self.offers.iter().zip(followed))
            .filter_map(|(offer, share)| {
                share.map(|share| Offer {
                    item: share.item,
                    count: share.count,
                    ..*offer
                })
            })
            .collect();
        let changed = offers != self.offers;
        if changed {
            self.offers = offers;
            self.locked = false;
        }
        self.drop_inside(after) || changed
    }
}
