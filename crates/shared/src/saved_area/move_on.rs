//! Real time standing still in a Saved Area's file: on loading, what lies in
//! it is as old as when it was saved, however long ago that was.

use super::{SavedArea, SavedThings};
use crate::item::Item;

impl SavedArea {
    /// Moves every real time in it on to `now` (seconds since 1970) from when
    /// it was saved, as if saved now. Nothing in one that doesn't say when.
    pub fn move_on_to(&mut self, now: u64) {
        let Some(saved_at) = self.saved_at else {
            return;
        };
        let secs = now.saturating_sub(saved_at);
        for level in &mut self.levels {
            level.things.move_on(secs);
        }
        self.saved_at = Some(saved_at.max(now));
    }
}

impl SavedThings {
    /// Things put down, and players' traps set, `secs` later.
    fn move_on(&mut self, secs: u64) {
        for item in self.items_mut() {
            item.lay_down_later(secs);
        }
        for expires in self.traps.iter_mut().filter_map(|t| t.expires.as_mut()) {
            *expires = expires.saturating_add(secs);
        }
    }

    /// Everything lying on the ground and on or in furniture that ages there
    /// (fireplaces hold only kindling, which doesn't).
    fn items_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        let ground = self.ground.values_mut().flatten();
        let benches = self.benches.values_mut().flat_map(|b| b.items_mut());
        let racks = self.racks.values_mut().flat_map(|r| r.items_mut());
        let bottles = self.bottle_racks.values_mut().flat_map(|r| r.items_mut());
        let bars = self.bars.values_mut().flat_map(|b| b.items_mut());
        let stores = self.stores.values_mut().flat_map(|s| s.items_mut());
        (ground.chain(benches).chain(racks))
            .chain(bottles)
            .chain(bars)
            .chain(stores)
    }
}
