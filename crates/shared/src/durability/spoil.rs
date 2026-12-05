//! Decay by kind (owner): how long something lasts at Common on its clock,
//! whether warmth paces it (what rots), and what it turns into at 0%. The
//! clock itself is `clock.rs`, preserving `preserve.rs`; these lifetimes are
//! first guesses.

use crate::butchery::Piece;
use crate::item::{Item, ItemKind};
use crate::livestock::HIDE_ROTS_AFTER_SECONDS;

const HOUR: u64 = 60 * 60;
const DAY: u64 = 24 * HOUR;

/// What a decayed item becomes at 0% (owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Spoils {
    /// One generic Rotten food item, its weight kept.
    RottenFood,
    /// Waste: hides, offal, herbs and pastes gone off.
    Waste,
    /// A murky spoiled potion.
    SpoiledPotion,
}

/// How an item decays: `seconds` of its clock at Common (quality lengthens
/// it by toughness), whether warmth paces it (`food::warmth_percent`: what
/// rots, stopped below freezing), and what it spoils into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DecayRule {
    pub seconds: u64,
    pub warmth: bool,
    pub spoils: Spoils,
}

/// How `item` decays, if it does. Flour, yeast (its own clock), casks,
/// vessels (opened drinks turn to vinegar by their own rule for now) and
/// everything made to last don't.
pub fn decay_rule(item: &Item) -> Option<DecayRule> {
    use Spoils::*;
    // Everything rots, warmth pacing it, but ointments, pastes and potions.
    let rot = |seconds, spoils| {
        Some(DecayRule {
            seconds,
            warmth: true,
            spoils,
        })
    };
    let rule = |seconds, spoils| {
        Some(DecayRule {
            seconds,
            warmth: false,
            spoils,
        })
    };
    match item.kind {
        ItemKind::Meat | ItemKind::RawMeat => rot(2 * DAY, RottenFood),
        ItemKind::AnimalPart => match item.butchered().map(|form| &form.piece) {
            Some(Piece::Hide) => rot(HIDE_ROTS_AFTER_SECONDS, Waste),
            _ => rot(DAY, Waste),
        },
        ItemKind::Fruit | ItemKind::Vegetable | ItemKind::Fungus => rot(7 * DAY, RottenFood),
        ItemKind::Egg => rot(21 * DAY, RottenFood),
        ItemKind::Dish | ItemKind::Intermediate => rot(3 * DAY, RottenFood),
        ItemKind::Bread => rot(5 * DAY, RottenFood),
        ItemKind::DwarvenBread => rot(90 * DAY, RottenFood),
        ItemKind::Herb => rot(14 * DAY, Waste),
        ItemKind::Ointment | ItemKind::Paste => rule(30 * DAY, Waste),
        ItemKind::Bottle if item.bottle().is_some_and(|bottle| bottle.is_potion()) => {
            rule(60 * DAY, SpoiledPotion)
        }
        _ => None,
    }
}
