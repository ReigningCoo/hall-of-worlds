//! Mobs shooting (ranged weapons plan PR 9): one made with a bow, sling,
//! crossbow or blowgun in hand and ammunition for it (`with_ammo`) keeps it
//! (`Archery`), and when it goes after an enemy keeps its distance and shoots
//! (`archer_turn`) by the same Ranged Attack rules as players (timing,
//! launch, spread, flight), stepping back when one comes close. It keeps a
//! range by its weapon (a third of how far it shoots, 4 to 8 cells: mob
//! combat abilities plan PR 2), backing off between shots, and is cornered
//! when no step takes it further (`cornered`). What leaves
//! is told to the server's flights as a `MobShot`, which takes the arrow out
//! of what the mob carries (`take_mob_ammo`), so what is left is found on its
//! body.
//!
//! Its sidearm (mob combat abilities plan PR 1): an archer is made with a
//! weapon for hand to hand too (`with_sidearm`), hung at its belt or in its
//! pack, and draws it when out of ammunition or cornered (`swap`), putting
//! what it shoots with in its pack (too long for it, dropping it, and only
//! when out of ammunition); once it has room and ammunition again it swaps
//! back. Swaps change its saved gear once every level has had its turn
//! (`make_swaps`), and the mob is worked out again from it (`Mob::regear`).

mod ammo;
mod loose;
mod sidearm;
mod step_back;
mod stow;
mod swap;
mod turn;

pub(super) use ammo::with_ammo;
pub(super) use loose::loose_shot;
pub(crate) use loose::{MobShot, take_mob_ammo};
pub(super) use sidearm::with_sidearm;
pub(super) use step_back::step_back;
pub(super) use swap::make_swaps;
pub(super) use turn::{TOO_NEAR, archer_turn, keep_range};

use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::ranged::{AmmoFrom, HeldLauncher, ammo_to_use};

/// What a mob shoots with, and the weapon it draws when it can't: worked out
/// from its gear (`Mob::regear`).
#[derive(Clone, Debug)]
pub(super) struct Archery {
    /// The bow, sling, crossbow or blowgun, held or in its pack.
    weapon: Item,
    /// Whether it holds it, rather than its sidearm.
    in_hand: bool,
    /// What it shoots, if it has any.
    quiver: Option<Quiver>,
    /// How many are left.
    left: u32,
    /// With the weapon in hand, its sidearm and drawing it.
    sidearm: Option<stow::Sidearm>,
    /// With the sidearm in hand, what swapping back costs.
    back: Option<u32>,
    /// A swap chosen, waiting to be made (`make_swaps`).
    swap: Option<swap::Swap>,
    /// Whether its last turn was a step back to keep its range, so this one
    /// shoots if it can.
    stepped: bool,
}

/// What an archer shoots, where it comes from.
#[derive(Clone, Debug)]
struct Quiver {
    /// One of what it shoots, as it was made.
    ammo: Item,
    /// The stack it comes from, in what it carries.
    stack: Id,
    /// Where it reaches for it (the pack, unless tied to a belt).
    from: AmmoFrom,
}

impl Archery {
    /// What `carrying` shoots with, if it holds something that shoots
    /// ammunition, or carries one with its sidearm in hand.
    pub(super) fn of(carrying: &Inventory) -> Option<Self> {
        let held = carrying.held_launcher().filter(HeldLauncher::shoots);
        let (weapon, in_hand) = match held {
            Some(held) => (held.item, true),
            None => (stow::carried_launcher(carrying)?, false),
        };
        let form = HeldLauncher::of(weapon)?.ranged()?;
        let quiver = ammo_to_use(carrying, form).and_then(|(stack, from)| {
            let found = carrying.find(stack)?;
            Some((found.count(), found.top().clone(), stack, from))
        });
        let left = quiver.as_ref().map_or(0, |found| found.0);
        let quiver = quiver.map(|(_, ammo, stack, from)| Quiver { ammo, stack, from });
        let (sidearm, back) = match in_hand {
            true => (stow::sidearm_draw(carrying, weapon.id), None),
            false => (None, stow::swap_back(&mut carrying.clone(), weapon.id)),
        };
        Some(Self {
            weapon: weapon.clone(),
            in_hand,
            quiver,
            left,
            sidearm,
            back,
            swap: None,
            stepped: false,
        })
    }

    /// Whether it can shoot: what it shoots with in hand, and something left
    /// to shoot.
    pub(super) fn ready(&self) -> bool {
        self.in_hand && self.left > 0 && self.quiver.is_some()
    }

    /// Whether it holds what it shoots with, rather than its sidearm.
    pub(super) fn in_hand(&self) -> bool {
        self.in_hand
    }

    /// What it shoots with and how many it has left (for looting, `desire`).
    pub(super) fn shoots(&self) -> Option<(&shared::ranged::RangedForm, u32)> {
        Some((HeldLauncher::of(&self.weapon)?.ranged()?, self.left))
    }

    fn held(&self) -> Option<HeldLauncher<'_>> {
        HeldLauncher::of(&self.weapon)
    }
}

#[cfg(test)]
mod swap_tests;
#[cfg(test)]
pub(super) mod tests;
