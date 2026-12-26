//! An arrow trap's own arrows (owner, 2026-12-25): one a character sets is
//! loaded with up to `MOST_LOADED` of the arrows they carry, and can't be set
//! with none. They are kept as they are, so what it shoots and what disarming
//! it gives back are the very arrows put in. A site's trap has only a number
//! of arrows (`SetTrap::arrows`), all of one make.

use super::SetTrap;
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::ranged::Ammo;

/// The most arrows a character's arrow trap is loaded with (owner), as many
/// as a site's ever has.
pub const MOST_LOADED: u8 = 12;

/// Whether an arrow trap shoots it.
fn is_arrow(item: &Item) -> bool {
    item.ammo()
        .is_some_and(|form| form.make.ammo == Ammo::Arrow)
}

impl Inventory {
    /// Whether they carry any arrow to load a trap with; never a quest item.
    pub fn has_arrows_to_load(&self) -> bool {
        self.stacks_where(is_arrow).next().is_some()
    }

    /// Takes up to `MOST_LOADED` arrows out of what is carried, wherever they
    /// are: whole ones before broken, then from the smallest stack, as
    /// shooting does (`ranged::ammo_to_use`).
    pub fn take_arrows_to_load(&mut self, new_id: &mut impl FnMut() -> Id) -> Vec<Item> {
        let mut stacks: Vec<(bool, u32, Id)> = (self.stacks_where(is_arrow))
            .map(|(stack, _)| {
                let broken = stack.ammo().is_some_and(|form| form.make.damaged);
                (broken, stack.count(), stack.id)
            })
            .collect();
        // Stable, so equal ones go in the order found.
        stacks.sort_by_key(|&(broken, count, _)| (broken, count));
        let mut left = u32::from(MOST_LOADED);
        let mut taken = Vec::new();
        for (_, count, stack) in stacks {
            let some = count.min(left);
            // `None` once enough are taken: nothing is lifted.
            let Some(part) = self.lift_count(stack, some, new_id) else {
                break;
            };
            if let Some(arrows) = self.hand_over(part) {
                left -= some;
                taken.push(arrows);
            }
        }
        taken
    }
}

impl SetTrap {
    /// Loads it with `arrows`, as they are.
    pub fn load(&mut self, arrows: Vec<Item>) {
        let count: u32 = arrows.iter().map(Item::count).sum();
        self.arrows = u8::try_from(count).unwrap_or(u8::MAX);
        self.loaded = arrows;
    }

    /// The stack its next arrow but `number` comes from, if it was loaded by
    /// hand.
    pub fn loaded_arrow(&self, number: u8) -> Option<&Item> {
        let mut before = u32::from(number);
        self.loaded.iter().find(|stack| {
            let here = before < stack.count();
            before = before.saturating_sub(stack.count());
            here
        })
    }

    /// Its next `count` arrows are gone from it.
    pub(super) fn spend_arrows(&mut self, count: u8) {
        self.arrows = self.arrows.saturating_sub(count);
        let mut left = u32::from(count);
        self.loaded.retain_mut(|stack| {
            let spent = left.min(stack.count);
            stack.count -= spent;
            left -= spent;
            stack.count > 0
        });
    }
}

#[cfg(test)]
mod tests;
