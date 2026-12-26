//! Wear too small to show at once (durability plan PR 4): footwear by the
//! cell, clothes and bags by the second and what strikes by the blow wear by
//! thousandths of a hundredth, kept per item until a whole hundredth is
//! owed. The server's alone: only it wears things, and a remainder lost when
//! a player leaves is less than a hundredth of a percent.

use std::collections::BTreeMap;

use crate::id::Id;
use crate::item::Inventory;

/// Thousandths of a hundredth of a percent owed, by item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WearOwed(BTreeMap<Id, u32>);

/// How much wearing things changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Worn {
    /// Something lost a hundredth or more.
    pub changed: bool,
    /// Something's tenth of a percent, what the popup shows, changed (or it
    /// broke): worth telling its player.
    pub seen: bool,
}

impl WearOwed {
    /// Adds `thousandths` owed by the carried item `id` to `inventory`, and
    /// wears it down by every whole hundredth now owed.
    pub fn wear(&mut self, inventory: &mut Inventory, id: Id, thousandths: u32) -> Worn {
        let owed = self.0.entry(id).or_default();
        *owed += thousandths;
        let whole = (*owed / 1000).min(u32::from(u16::MAX)) as u16;
        *owed %= 1000;
        let Some(before) = inventory.find(id).map(|item| item.condition.now) else {
            self.0.remove(&id);
            return Worn::default();
        };
        if whole == 0 || !inventory.wear_down(id, whole) {
            return Worn::default();
        }
        let after = inventory.find(id).map_or(0, |item| item.condition.now);
        Worn {
            changed: true,
            seen: before / 10 != after / 10 || after == 0,
        }
    }

    /// Forgets what isn't carried any more.
    pub fn keep_carried(&mut self, inventory: &Inventory) {
        self.0.retain(|id, _| inventory.find(*id).is_some());
    }
}

impl Worn {
    /// Both together.
    pub fn and(self, other: Self) -> Self {
        Self {
            changed: self.changed || other.changed,
            seen: self.seen || other.seen,
        }
    }
}
