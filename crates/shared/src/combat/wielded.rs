//! `Wielded`: what a creature fights with, from what it holds.

use crate::id::Id;
use crate::item::Inventory;

use super::{HeldShield, Weapon};

/// The weapons in a creature's hands: the main hand's always the bigger (owner,
/// 2026-11-07: nobody is left or right handed), and an off hand only when both
/// hold one. Bare hands when nothing is held. A held shield is never a
/// weapon: it is kept apart (shields plan PR 1), filling its hand; one slung
/// on the back (PR 6) beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wielded {
    pub main: Weapon,
    pub off: Option<Weapon>,
    pub shield: Option<HeldShield>,
    /// A shield slung on the back: Defence from behind, less from the front.
    pub slung: Option<HeldShield>,
}

impl Wielded {
    /// What this inventory holds (`Location::Held`), and has slung.
    pub fn of(inventory: &Inventory) -> Self {
        let held = held_weapons(inventory);
        Self {
            main: held.first().map_or(Weapon::UNARMED, |(weapon, _)| *weapon),
            off: held.get(1).map(|(weapon, _)| *weapon),
            shield: (inventory.worn.iter())
                .filter(|item| !item.is_slung())
                .find_map(HeldShield::of),
            slung: (inventory.worn.iter())
                .filter(|item| item.is_slung())
                .find_map(HeldShield::of),
        }
    }

    /// The held item making blows with the main hand, or the off hand: `None`
    /// unarmed (for a coating on it, `shared::coating`).
    pub fn item_of(inventory: &Inventory, off_hand: bool) -> Option<Id> {
        let held = held_weapons(inventory);
        held.get(usize::from(off_hand)).map(|(_, id)| *id)
    }

    /// Whether it has a weapon in each hand, so dual wielding counts.
    pub fn is_dual(&self) -> bool {
        self.off.is_some()
    }

    /// The weapon making the `n`th attack: hands take turns when dual wielding,
    /// the main hand first. With `true` for the off hand.
    pub fn for_attack(&self, n: u64) -> (Weapon, bool) {
        match self.off {
            Some(off) if n % 2 == 1 => (off, true),
            _ => (self.main, false),
        }
    }
}

/// The held weapons with their items' ids, heaviest to swing first; ties by
/// weight, then length, so both sides agree.
fn held_weapons(inventory: &Inventory) -> Vec<(Weapon, Id)> {
    let mut held: Vec<(Weapon, Id)> = inventory
        .worn
        .iter()
        .filter(|item| item.is_held())
        .filter_map(|item| Weapon::of(item).map(|weapon| (weapon, item.id)))
        .collect();
    held.sort_by_key(|(weapon, _)| {
        std::cmp::Reverse((weapon.handling_grams(), weapon.grams, weapon.length_mm))
    });
    held
}
