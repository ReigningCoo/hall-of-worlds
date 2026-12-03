//! What is sheathed where (leatherwork plan PR 2): the weapon in a holder
//! hung from the belt, whether a carried item lies in one, and which empty
//! one a held weapon would go back into.

use crate::id::Id;
use crate::item::{Holder, Inventory, Item};

impl Inventory {
    /// Whether this is a weapon's holder hung from the belt.
    pub fn is_hung(&self, id: Id) -> bool {
        self.tied_in(true).any(|holder| holder.id == id)
    }

    /// The weapon in this hung holder, if it is one and holds one.
    pub fn sheathed_in(&self, holder: Id) -> Option<&Item> {
        if !self.is_hung(holder) {
            return None;
        }
        let grid = self.grid(Holder::Inside(holder))?;
        grid.first().map(|placed| &placed.item)
    }

    /// Whether this carried item lies in a hung holder: drawing it is quick.
    pub fn is_sheathed(&self, id: Id) -> bool {
        matches!(self.placed(id), Some((Holder::Inside(holder), _)) if self.is_hung(holder))
    }

    /// The first empty hung holder that takes this held weapon, in hung order:
    /// where putting it back puts it. `None` if it isn't held.
    pub fn sheath_for_held(&self, id: Id) -> Option<Id> {
        let weapon = (self.worn.iter()).find(|item| item.id == id && item.is_held())?;
        self.tied_in(true)
            .find(|holder| self.sheathed_in(holder.id).is_none() && super::takes(holder, weapon))
            .map(|holder| holder.id)
    }

    /// Whether Draw Weapon has anything to do: a weapon sheathed to draw, or
    /// one held with an empty holder hung for it.
    pub fn may_draw(&self) -> bool {
        let sheathed = self
            .tied_in(true)
            .any(|holder| self.sheathed_in(holder.id).is_some());
        sheathed || (self.worn.iter()).any(|item| self.sheath_for_held(item.id).is_some())
    }
}
