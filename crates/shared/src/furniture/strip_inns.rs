//! What lies on a piece with places, without The Way Inn's own things
//! (`item::OfInn`).

use super::Held;
use crate::item::{Item, strip_placed};

impl Held {
    /// Takes everything of the inn's off it. An inn's drink goes from its
    /// container, which stays: given back if it no longer has a place there.
    pub fn strip_inns(&mut self) -> Vec<Item> {
        if let Self::Store(stored) = self {
            strip_placed(&mut stored.items);
            return Vec::new();
        }
        let inns: Vec<_> = (self.items())
            .filter(|item| item.holds_inns())
            .map(|item| item.id)
            .collect();
        let mut left = Vec::new();
        for id in inns {
            let Some(item) = self.take(id).and_then(Item::without_inns) else {
                continue;
            };
            if self.put(item.clone()).is_err() {
                left.push(item);
            }
        }
        left
    }
}
