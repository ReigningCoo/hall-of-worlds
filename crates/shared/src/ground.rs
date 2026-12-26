//! What can be told of something on the ground from afar: how full its bag looks,
//! a heap of coins, the cask standing there, the logs or the ammunition lying there, or the
//! shield standing there.
//! What is in it is only told to someone within reach of it. See
//! `docs/context/shared/ground.md`.

use serde::{Deserialize, Serialize};

use crate::item::Item;

mod reach;

pub use reach::{ARM_REACH, in_reach, nearest_in_reach, reach};

/// How full a bag on the ground looks, by the weight of all in it, or the
/// biggest cask lying loose in it. Saved in what characters remember.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Load {
    /// Almost flat.
    Flat,
    Slack,
    Half,
    Full,
    Bulging,
    /// A cask standing there (`shared::cask`), whatever else is with it.
    Cask(crate::cask::CaskLook),
    /// Logs lying there (`shared::woodcutting`), whatever else is with them
    /// but a cask: the first one's wood, and how many show, 1 to `MOST_LOGS`.
    Logs {
        wood: crate::material::Material,
        count: u8,
    },
    /// Nothing but ammunition lying there (ranged weapons plan PR 6: a shot
    /// that missed, or arrows dropped): the first stack's make and shaft,
    /// and how many show, 1 to `MOST_AMMO`.
    Ammo {
        make: crate::ranged::AmmoMake,
        shaft: Option<crate::material::Material>,
        count: u8,
    },
    /// A shield standing there on its own, facing its way (shields plan PR
    /// 8, `shield::PlacedShield`).
    Shield(crate::shield::PlacedShield),
    /// Loose coins in a heap, `HEAP_COINS` or more, whatever lies among them
    /// (a dragon's hoard, `mob::hoard`).
    Coins,
}

/// How many coins lie in a heap rather than in a bag.
pub const HEAP_COINS: u32 = 30;

/// The most logs a pile shows: three or more look alike (owner).
pub const MOST_LOGS: u8 = 3;

/// The most pieces of ammunition a pile shows (Claude's, as logs).
pub const MOST_AMMO: u8 = 3;

impl Load {
    /// Every bag's look (casks have their own).
    pub const ALL: [Self; 5] = [
        Self::Flat,
        Self::Slack,
        Self::Half,
        Self::Full,
        Self::Bulging,
    ];

    /// How full a bag this heavy looks, in grams. First guesses.
    pub fn of_weight(grams: u32) -> Self {
        match grams {
            0..200 => Self::Flat,
            200..1_000 => Self::Slack,
            1_000..5_000 => Self::Half,
            5_000..15_000 => Self::Full,
            _ => Self::Bulging,
        }
    }

    /// How full a bag holding these looks, or the biggest cask among them,
    /// or the logs among them, or a heap of coins, or the ammunition when that
    /// is all there is;
    /// a shield standing there before all (it lies alone).
    pub fn of(items: &[Item]) -> Self {
        if let Some(placed) = items.iter().find_map(crate::shield::PlacedShield::of) {
            return Self::Shield(placed);
        }
        let cask = items
            .iter()
            .filter_map(Item::cask)
            .max_by_key(|cask| cask.size);
        if let Some(cask) = cask {
            return Self::Cask(cask.look());
        }
        let mut logs = items
            .iter()
            .filter_map(|item| Some((item.log()?, item.count())));
        if let Some((first, count)) = logs.next() {
            let count = logs.fold(count, |all, (_, count)| all.saturating_add(count));
            return Self::Logs {
                wood: first.wood,
                count: count.min(u32::from(MOST_LOGS)) as u8,
            };
        }
        let coins = items.iter().filter(|item| item.kind.coin_value().is_some());
        if coins.map(Item::count).sum::<u32>() >= HEAP_COINS {
            return Self::Coins;
        }
        if let Some(ammo) = Self::all_ammo(items) {
            return ammo;
        }
        let grams = items.iter().map(Item::total_weight).sum();
        Self::of_weight(grams)
    }

    /// The ammunition lying there, if nothing else is.
    fn all_ammo(items: &[Item]) -> Option<Self> {
        let first = items.first()?.ammo()?;
        let mut count: u32 = 0;
        for item in items {
            item.ammo()?;
            count = count.saturating_add(item.count());
        }
        Some(Self::Ammo {
            make: first.make,
            shaft: first.shaft,
            count: count.clamp(1, u32::from(MOST_AMMO)) as u8,
        })
    }
}

#[cfg(test)]
mod tests;
