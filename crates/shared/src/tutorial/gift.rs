//! `Gift`: something the tutorial hands a player (what the chest holds, what
//! the cook gives, a quest's reward), described here and made by the server,
//! which gives items their ids and rolls their forms.

use serde::{Deserialize, Serialize};

use crate::item::{ItemKind, Quality};

/// One thing given, at Common quality unless it has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gift {
    /// An item of this kind rolled as usual (a belt, a keyring, a pouch, a
    /// herb pouch, a mortar and pestle...).
    Item(ItemKind),
    /// A couple of candles: the candles kind, this many.
    Candles(u32),
    /// A kitchen knife: a knife rolled as the cook's kind.
    KitchenKnife,
    /// A waterskin: an empty vessel of that kind.
    Waterskin,
    /// A bottle of a Mana potion.
    ManaPotion,
    /// Hen's eggs, counted.
    Eggs(u32),
    /// Bottles of plain water, counted (100 ml each).
    Water(u32),
    /// A recipe scroll of this dish (its key).
    Recipe(String),
}

impl Gift {
    /// The kind of item it is made as.
    pub fn kind(&self) -> ItemKind {
        match self {
            Self::Item(kind) => *kind,
            Self::Candles(_) => ItemKind::Candles,
            Self::KitchenKnife => ItemKind::Knife,
            Self::Waterskin => ItemKind::Vessel,
            Self::ManaPotion => ItemKind::Bottle,
            Self::Eggs(_) => ItemKind::Egg,
            Self::Water(_) => ItemKind::Bottle,
            Self::Recipe(_) => ItemKind::Recipe,
        }
    }

    /// How many of it: counted gifts their count, else 1.
    pub fn count(&self) -> u32 {
        match self {
            Self::Candles(count) | Self::Eggs(count) | Self::Water(count) => *count,
            _ => 1,
        }
    }

    /// The quality it is made at.
    pub fn quality(&self) -> Quality {
        Quality::Common
    }
}
