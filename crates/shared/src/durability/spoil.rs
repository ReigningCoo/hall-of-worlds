//! Decay by kind (owner): how long something lasts at Common on its clock,
//! and what it turns into at 0%. The clocks themselves (playtime carried,
//! world time on the ground, warmth) and preserving come with PR 2; these
//! lifetimes are first guesses.

use crate::butchery::Piece;
use crate::item::{Item, ItemKind};
use crate::livestock::HIDE_ROTS_AFTER_SECONDS;

const HOUR: u64 = 60 * 60;
const DAY: u64 = 24 * HOUR;

/// What a decayed item becomes at 0% (owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spoils {
    /// One generic Rotten food item, its weight kept.
    RottenFood,
    /// Waste: hides, offal, herbs and pastes gone off.
    Waste,
    /// A murky spoiled potion.
    SpoiledPotion,
}

/// How an item decays: `seconds` of its clock at Common (quality lengthens
/// it by toughness), and what it spoils into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DecayRule {
    pub seconds: u64,
    pub spoils: Spoils,
}

/// How `item` decays, if it does. Flour, yeast (its own clock), casks,
/// vessels (opened drinks turn to vinegar by their own rule for now) and
/// everything made to last don't.
pub fn decay_rule(item: &Item) -> Option<DecayRule> {
    use Spoils::*;
    let rule = |seconds, spoils| Some(DecayRule { seconds, spoils });
    match item.kind {
        ItemKind::Meat | ItemKind::RawMeat => rule(2 * DAY, RottenFood),
        ItemKind::AnimalPart => match item.butchered().map(|form| &form.piece) {
            Some(Piece::Hide) => rule(HIDE_ROTS_AFTER_SECONDS, Waste),
            _ => rule(DAY, Waste),
        },
        ItemKind::Fruit | ItemKind::Vegetable | ItemKind::Fungus => rule(7 * DAY, RottenFood),
        ItemKind::Egg => rule(21 * DAY, RottenFood),
        ItemKind::Dish | ItemKind::Intermediate => rule(3 * DAY, RottenFood),
        ItemKind::Bread => rule(5 * DAY, RottenFood),
        ItemKind::DwarvenBread => rule(90 * DAY, RottenFood),
        ItemKind::Herb => rule(14 * DAY, Waste),
        ItemKind::Ointment | ItemKind::Paste => rule(30 * DAY, Waste),
        ItemKind::Bottle if item.bottle().is_some_and(|bottle| bottle.is_potion()) => {
            rule(60 * DAY, SpoiledPotion)
        }
        _ => None,
    }
}
