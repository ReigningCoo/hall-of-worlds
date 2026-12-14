//! What bandits, hedge mages and outlaws start with (Bestiary plan PR 3): a
//! placed band's own gear, ranged weapons and purse, over its race's (none,
//! for humans and elves). Padded armour, leather boots and gloves, short
//! swords and knives, bows and crossbows; hedge mages a robe, a hood and a
//! staff. Richer than goblins. First guesses.

use crate::item::ItemKind;

/// A gear table: for each chance, in 100, of having something there, the
/// kinds it could be and how much each weighs (`gear::gear_of`'s).
pub(super) type Places = &'static [(u64, &'static [(ItemKind, u64)])];

/// A placed band's gear (`Member::placed_key`), if its key has any.
pub(super) fn band_gear_of(key: &str) -> Option<Places> {
    use ItemKind::{
        ArmingCap, Belt, Boots, Cloak, Dagger, Gambeson, Gloves, Hood, Knife, PaddedChausses,
        PaddedGloves, Pouch, Robe, Shirt, ShortSword, Staff, Sword, Trousers,
    };
    let gear: Places = match key {
        "bandits" => &[
            (100, &[(Shirt, 1)]),
            (100, &[(Trousers, 1)]),
            (80, &[(Boots, 1)]),
            (70, &[(Gambeson, 1)]),
            (30, &[(PaddedChausses, 1)]),
            (40, &[(Gloves, 2), (PaddedGloves, 1)]),
            (40, &[(Hood, 2), (ArmingCap, 1), (Cloak, 1)]),
            (60, &[(Belt, 1)]),
            (85, &[(ShortSword, 4), (Sword, 1), (Dagger, 2), (Knife, 1)]),
            (30, &[(Pouch, 1)]),
        ],
        "hedge_mages" => &[
            (100, &[(Robe, 1)]),
            (70, &[(Hood, 1)]),
            (60, &[(Boots, 1)]),
            (60, &[(Belt, 1)]),
            (70, &[(Staff, 3), (Dagger, 1)]),
            (50, &[(Pouch, 1)]),
        ],
        "outlaws" => &[
            (100, &[(Shirt, 1)]),
            (100, &[(Trousers, 1)]),
            (80, &[(Boots, 1)]),
            (60, &[(Cloak, 2), (Hood, 1)]),
            (50, &[(Gambeson, 1)]),
            (40, &[(Gloves, 1)]),
            (70, &[(ShortSword, 2), (Knife, 1), (Dagger, 1)]),
        ],
        _ => return None,
    };
    Some(gear)
}

/// A placed band's ranged weapon: its chance, in 100, and the kinds it could
/// be with how much each weighs (`ranged_gear::ranged_gear_of`'s).
pub(super) fn band_ranged_of(key: &str) -> Option<(u64, &'static [(ItemKind, u64)])> {
    use ItemKind::{Bow, Crossbow};
    match key {
        "bandits" => Some((50, &[(Bow, 2), (Crossbow, 2)])),
        "outlaws" => Some((90, &[(Bow, 1)])),
        _ => None,
    }
}

/// A placed band's purse: the chance in 100 of having any, and the least and
/// most it then has, in copper (`purse::purse_of`'s). Richer than goblins'.
pub(super) fn band_purse_of(key: &str) -> Option<(u64, u64, u64)> {
    match key {
        "bandits" => Some((70, 20, 800)),
        "hedge_mages" => Some((60, 30, 1000)),
        "outlaws" => Some((50, 20, 600)),
        _ => None,
    }
}
