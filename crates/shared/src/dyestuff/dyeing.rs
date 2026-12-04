//! `Dyeing`: the colour a dyestuff gives and the mordant it wants, for bought
//! dyestuffs and the plants that dye.

use serde::{Deserialize, Serialize};

use super::Dyestuff;
use crate::herb::Rgb;
use crate::item::{Item, ItemKind};

/// What fixes a dye in the fibre (research: alum chiefly, iron for blacks).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mordant {
    /// Fast without one: woad and indigo vats, orchil, murex, safflower.
    None,
    Alum,
    /// A scrap of iron: oak galls' black.
    Iron,
}

/// What a dyestuff gives: its colour, and the mordant it wants (without it,
/// a quality step poorer: PR 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Dyeing {
    pub colour: Rgb,
    pub mordant: Mordant,
}

/// Which table a dye plant is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Plant {
    Herb,
    Fruit,
    Vegetable,
}

/// A plant that dyes: its table and key, and what it gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlantDye {
    pub plant: Plant,
    pub key: &'static str,
    pub dyeing: Dyeing,
}

const fn dye(plant: Plant, key: &'static str, colour: Rgb, mordant: Mordant) -> PlantDye {
    PlantDye {
        plant,
        key,
        dyeing: Dyeing { colour, mordant },
    }
}

/// Every plant that dyes (research's dyes table; colours Claude's guesses):
/// woad, weld and madder were Europe's three staples.
pub const PLANT_DYES: [PlantDye; 9] = [
    dye(Plant::Herb, "woad", Rgb(58, 92, 150), Mordant::None),
    dye(Plant::Herb, "weld", Rgb(222, 200, 62), Mordant::Alum),
    dye(Plant::Herb, "madder", Rgb(172, 44, 40), Mordant::Alum),
    dye(
        Plant::Herb,
        "saffron_crocus",
        Rgb(240, 180, 30),
        Mordant::Alum,
    ),
    dye(Plant::Herb, "turmeric", Rgb(232, 170, 24), Mordant::None),
    dye(Plant::Herb, "henna", Rgb(150, 72, 40), Mordant::None),
    // Walnut hulls.
    dye(Plant::Fruit, "walnut", Rgb(100, 70, 46), Mordant::None),
    dye(Plant::Fruit, "elder", Rgb(92, 60, 110), Mordant::Alum),
    // Onion skins.
    dye(Plant::Vegetable, "onion", Rgb(192, 132, 50), Mordant::Alum),
];

impl Dyeing {
    /// What a plant in `plant`'s table with `key` dyes, if it does.
    pub fn of_plant(plant: Plant, key: &str) -> Option<Self> {
        (PLANT_DYES.iter())
            .find(|dye| dye.plant == plant && dye.key == key)
            .map(|dye| dye.dyeing)
    }

    /// What an item dyes, if anything: a bought dyestuff, or a dye plant's
    /// herb, fruit or vegetable.
    pub fn of(item: &Item) -> Option<Self> {
        match item.kind {
            ItemKind::Dyestuff => Some(item.dyestuff()?.dyestuff.dyeing()),
            ItemKind::Herb => Self::of_plant(Plant::Herb, &item.herb()?.herb),
            ItemKind::Fruit => Self::of_plant(Plant::Fruit, &item.fruit()?.fruit),
            ItemKind::Vegetable => Self::of_plant(Plant::Vegetable, &item.vegetable()?.vegetable),
            _ => None,
        }
    }
}

impl Dyestuff {
    /// Every bought dyestuff then every dye plant, with what each gives.
    pub fn every_dyeing() -> impl Iterator<Item = Dyeing> {
        (Self::ALL.into_iter().map(Self::dyeing)).chain(PLANT_DYES.iter().map(|dye| dye.dyeing))
    }
}
