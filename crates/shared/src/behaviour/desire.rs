//! What each `Desire` is for (mob behaviour plan PR 9): which kinds of item on
//! the ground a mob that has it goes for and takes. Those for its gear (mob
//! combat abilities plan PR 7) only say which kinds might be worth it: the
//! server judges each item against what the mob has.

use super::Desire;
use crate::item::{ItemCategory, ItemKind};

impl Desire {
    /// Every desire, in order.
    pub const ALL: [Self; 6] = [
        Self::Food,
        Self::Coins,
        Self::Weapons,
        Self::Armour,
        Self::Potions,
        Self::Ammo,
    ];

    /// Whether one with this desire wants this kind of item: food is anything
    /// in the Food category, coins any coin, weapons anything in the Weapons
    /// category, armour anything in the Armour category or a shield, potions
    /// a bottle, ammunition any ammunition.
    pub fn wants(self, kind: ItemKind) -> bool {
        match self {
            Self::Food => kind.category() == ItemCategory::Food,
            Self::Coins => kind.coin_value().is_some(),
            Self::Weapons => kind.category() == ItemCategory::Weapons,
            Self::Armour => kind.category() == ItemCategory::Armour || kind == ItemKind::Shield,
            Self::Potions => kind == ItemKind::Bottle,
            Self::Ammo => kind.is_ammo(),
        }
    }

    /// Whether what it wants goes into its gear, to use, and is taken only
    /// when worth it to it: weapons, armour, potions and ammunition. Food and
    /// coins are only carried.
    pub fn for_gear(self) -> bool {
        !matches!(self, Self::Food | Self::Coins)
    }

    /// Whether any of `desires` wants this kind of item.
    pub fn any_wants(desires: &[Self], kind: ItemKind) -> bool {
        desires.iter().any(|desire| desire.wants(kind))
    }
}

#[cfg(test)]
mod tests;
