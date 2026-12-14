//! Which weapons a kind's hands take (bestiary plan PR 2): minotaurs swing
//! two-handed axes and hammers, and birdfolk, whose hands are at the ends of
//! their wings, hold only one-handed things; and whoever starts with a shield
//! (a scorpion man's beside his spear) holds a one-handed weapon beside it.
//! The server makes a mob's weapons again until they suit it (`suits_hands`).

use crate::creature::CreatureKind;
use crate::item::Item;
use crate::item_form::ItemForm;

/// What a kind's weapons must be, if anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GearHands {
    /// Held in both hands.
    Two,
    /// Held in one hand.
    One,
}

/// What this kind's weapons must be; `None` for any.
pub fn gear_hands(kind: CreatureKind) -> Option<GearHands> {
    match kind {
        CreatureKind::Minotaur => Some(GearHands::Two),
        CreatureKind::Birdfolk => Some(GearHands::One),
        _ => None,
    }
}

/// Whether a mob of `kind` may start with `item`: anything not a weapon, and
/// a weapon held as its kind's hands want it, in one hand if it starts with a
/// shield (`beside_shield`) to hold in the other.
pub fn suits_hands(kind: CreatureKind, item: &Item, beside_shield: bool) -> bool {
    let two = match &item.form {
        Some(ItemForm::Blade(blade)) => blade.hands == crate::blade::Hands::Two,
        Some(ItemForm::Blunt(blunt)) => blunt.two_handed(),
        Some(ItemForm::Ranged(ranged)) => ranged.hands() == 2,
        _ => return true,
    };
    if beside_shield && two {
        return false;
    }
    match gear_hands(kind) {
        Some(GearHands::Two) => two,
        Some(GearHands::One) => !two,
        None => true,
    }
}

#[cfg(test)]
#[path = "hands_tests.rs"]
mod tests;
