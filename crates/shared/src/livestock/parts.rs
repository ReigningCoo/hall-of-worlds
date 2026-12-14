//! Organs, fats and other parts butchering gives, each naming the animals it
//! comes from (`Animals`) and any condition (`Only`).

use serde::{Deserialize, Serialize};

use super::{Carcass, Class, LivestockDef};
use crate::herb;

/// Animals a part comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Animals {
    /// Every mammal, bird and reptile (never an insect).
    All,
    Mammals,
    Birds,
    /// Those that chew the cud (`LivestockDef::ruminant`).
    Ruminants,
    /// One animal, by key.
    Animal(String),
}

impl Animals {
    pub fn includes(&self, def: &LivestockDef) -> bool {
        self.includes_carcass(&Carcass::of_def(def))
    }

    /// As `includes`, for a kept or hunted animal.
    pub fn includes_carcass(&self, animal: &Carcass) -> bool {
        match self {
            Self::All => animal.class != Class::Insect,
            Self::Mammals => animal.class == Class::Mammal,
            Self::Birds => animal.class == Class::Bird,
            Self::Ruminants => animal.ruminant,
            Self::Animal(key) => key == animal.key,
        }
    }
}

/// Only some of those animals give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Only {
    /// A young animal (calf, lamb, kid).
    Young,
    /// An old one.
    Old,
    /// An uncastrated male.
    IntactMale,
    /// One fattened for it (foie gras).
    Fattened,
    /// While its antlers grow.
    GrowingAntlers,
}

/// Whether any of `from` and none of `except` is this animal.
fn comes_from(from: &[Animals], except: &[String], animal: &Carcass) -> bool {
    let excepted = except.iter().any(|key| key == animal.key);
    from.iter().any(|from| from.includes_carcass(animal)) && !excepted
}

/// An organ, with what it is good for and how hard it is to take
/// (`organ_requirement`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organ {
    pub key: String,
    pub name: String,
    pub from: Vec<Animals>,
    #[serde(default)]
    pub except: Vec<String>,
    #[serde(default)]
    pub only: Option<Only>,
    /// As food, in words.
    #[serde(default)]
    pub food: String,
    /// What it would do in a potion, proposed (decision 10: Alchemy's use of
    /// organs is still to be decided).
    #[serde(default)]
    pub effects: Vec<herb::Effect>,
    /// Other uses, in words.
    #[serde(default)]
    pub other: String,
    /// The base percent butchering gave it (decision 9), now how easy it is
    /// to take whole: the lower, the harder (`organ_requirement`).
    pub base: u8,
    /// A rare stone, there or not by a roll at death (`stone_chance`).
    #[serde(default)]
    pub stone: bool,
    /// Taken only into an empty bottle (blood, decision 12).
    #[serde(default)]
    pub bottled: bool,
    /// What quests might want it for.
    #[serde(default)]
    pub quest: String,
}

impl Organ {
    pub fn comes_from(&self, def: &LivestockDef) -> bool {
        self.comes_from_carcass(&Carcass::of_def(def))
    }

    /// As `comes_from`, for a kept or hunted animal.
    pub fn comes_from_carcass(&self, animal: &Carcass) -> bool {
        comes_from(&self.from, &self.except, animal)
    }
}

/// A fat. Every animal fat can stand in for an oil as an ointment base
/// (decision 11).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fat {
    pub key: String,
    pub name: String,
    pub from: Vec<Animals>,
    /// The fat it is rendered from (tallow from suet), if not taken as it is.
    #[serde(default)]
    pub rendered_from: Option<String>,
    #[serde(default)]
    pub note: String,
}

impl Fat {
    pub fn comes_from(&self, def: &LivestockDef) -> bool {
        self.comes_from_carcass(&Carcass::of_def(def))
    }

    /// As `comes_from`, for a kept or hunted animal.
    pub fn comes_from_carcass(&self, animal: &Carcass) -> bool {
        comes_from(&self.from, &[], animal)
    }
}

/// Bones, horn, feathers and the rest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub key: String,
    pub name: String,
    pub from: Vec<Animals>,
    #[serde(default)]
    pub only: Option<Only>,
    /// What it is used for, in words.
    pub uses: String,
}

impl Part {
    pub fn comes_from(&self, def: &LivestockDef) -> bool {
        self.comes_from_carcass(&Carcass::of_def(def))
    }

    /// As `comes_from`, for a kept or hunted animal.
    pub fn comes_from_carcass(&self, animal: &Carcass) -> bool {
        comes_from(&self.from, &[], animal)
    }
}
