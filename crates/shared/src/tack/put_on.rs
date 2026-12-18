//! Putting tack on a pet whole: the piece it wore before comes off with
//! everything still in its pack, for its owner (`put_on_tack`).

use crate::item::{Inventory, Item};
use crate::wear::WearRefused;

impl Inventory {
    /// Puts `item`, a piece of tack, on this beast, taking off the piece it
    /// wore (unlocked, its pack still full), which is handed back. Nothing
    /// changes if it can't wear it.
    pub fn put_on_tack(&mut self, item: Item) -> Result<Option<Item>, WearRefused> {
        let mut after = self.clone();
        let old = (after.worn.iter().position(|worn| worn.tack().is_some()))
            .map(|at| after.worn.remove(at));
        let id = item.id;
        after.wear_new(item)?;
        after.set_locked(id, true);
        *self = after;
        Ok(old.map(|mut old| {
            old.set_locked(false);
            old
        }))
    }
}
