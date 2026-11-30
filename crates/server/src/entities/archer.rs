//! Mobs shooting (ranged weapons plan PR 9): one made with a bow, sling,
//! crossbow or blowgun in hand and ammunition for it (`with_ammo`) keeps it
//! (`Archery`), and when it goes after an enemy keeps its distance and shoots
//! (`archer_turn`) by the same Ranged Attack rules as players (timing,
//! launch, spread, flight), stepping back when one comes close and fighting
//! hand to hand only when cornered or out of ammunition. What leaves is told
//! to the server's flights as a `MobShot`, which takes the arrow out of what
//! the mob carries (`take_mob_ammo`), so what is left is found on its body.

mod ammo;
mod loose;
mod step_back;
mod turn;

pub(super) use ammo::with_ammo;
pub(super) use loose::loose_shot;
pub(crate) use loose::{MobShot, take_mob_ammo};
pub(super) use turn::archer_turn;

use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::ranged::{AmmoFrom, HeldLauncher, ammo_to_use};

/// What a mob shoots with, kept from what it was made with: mobs don't change
/// what they hold.
#[derive(Clone, Debug)]
pub(super) struct Archery {
    /// The bow, sling, crossbow or blowgun held.
    weapon: Item,
    /// One of what it shoots, as it was made.
    ammo: Item,
    /// The stack it comes from, in what it carries.
    stack: Id,
    /// Where it reaches for it (the pack, unless tied to a belt).
    from: AmmoFrom,
    /// How many are left.
    left: u32,
}

impl Archery {
    /// What `carrying` shoots with, if it holds something that shoots
    /// ammunition and has some for it.
    pub(super) fn of(carrying: &Inventory) -> Option<Self> {
        let held = carrying.held_launcher()?;
        let form = held.ranged().filter(|_| held.shoots())?;
        let (stack, from) = ammo_to_use(carrying, form)?;
        let found = carrying.find(stack)?;
        Some(Self {
            weapon: held.item.clone(),
            ammo: found.top().clone(),
            stack,
            from,
            left: found.count(),
        })
    }

    /// Whether it has anything left to shoot.
    pub(super) fn ready(&self) -> bool {
        self.left > 0
    }

    fn held(&self) -> Option<HeldLauncher<'_>> {
        HeldLauncher::of(&self.weapon)
    }
}

#[cfg(test)]
mod tests;
