//! What an animal takes as food when being tamed: plants (fruit, vegetables,
//! grain and herbs), meat (meat and eggs) or both, by its kept diet
//! (`livestock::Diet`) or, for wild ones, whether it hunts.

use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Inventory, ItemKind};
use crate::livestock::{Diet, Livestock};

use super::is_predator;

/// What an animal eats, broadly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eats {
    Plants,
    Meat,
    Both,
}

const PLANTS: [ItemKind; 3] = [ItemKind::Fruit, ItemKind::Vegetable, ItemKind::Herb];
const MEAT: [ItemKind; 2] = [ItemKind::Meat, ItemKind::Egg];

/// Animals eating anything, beyond kept omnivores: bears, boars, crows and
/// ravens.
const OMNIVORES: [CreatureKind; 4] = [
    CreatureKind::Bear,
    CreatureKind::Boar,
    CreatureKind::Crow,
    CreatureKind::Raven,
];

/// What a creature of `kind` eats: a kept animal by its diet, a wild one
/// meat if it hunts or scavenges, else plants.
pub fn eats(kind: CreatureKind) -> Eats {
    if OMNIVORES.contains(&kind) {
        return Eats::Both;
    }
    if let Some(def) = Livestock::built_in().by_kind(kind) {
        return match def.diet {
            Diet::Omnivore => Eats::Both,
            _ => Eats::Plants,
        };
    }
    match is_predator(kind) {
        true => Eats::Meat,
        false => Eats::Plants,
    }
}

impl Eats {
    /// The kinds of item it takes.
    pub fn kinds(self) -> &'static [ItemKind] {
        const BOTH: [ItemKind; 5] = [
            ItemKind::Meat,
            ItemKind::Egg,
            ItemKind::Fruit,
            ItemKind::Vegetable,
            ItemKind::Herb,
        ];
        match self {
            Self::Plants => &PLANTS,
            Self::Meat => &MEAT,
            Self::Both => &BOTH,
        }
    }
}

/// The carried stack one piece of food is offered from, for a creature of
/// `kind`: the first kind it eats that is carried (`Inventory::stack_to_use`).
pub fn food_for(carried: &Inventory, kind: CreatureKind) -> Option<Id> {
    (eats(kind).kinds().iter()).find_map(|&item| carried.stack_to_use(item))
}
