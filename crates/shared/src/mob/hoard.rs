//! Hoards (dragons plan PR 4): what a dragon sleeps on, coins and a few good
//! things, more the bigger it is. It lies on the ground under the edges of it,
//! in heaps, not carried: someone quiet can reach the nearest heaps while it
//! sleeps, and the rest once it is gone. Rolled from the dragon's own seed;
//! the server lays it once, when the dragon is first about.

use super::Spawn;
use crate::creature::{CreatureKind, Size};
use crate::item::{ItemKind, Quality};
use crate::quest::PRIZE_KINDS;
use crate::rng::Seed;
use crate::spot::Spot;

/// How far from the middle of whoever sleeps on it each heap lies, in units:
/// under the edge of a Giant, so that anyone beside it can reach the heap.
const HEAPS_OUT: i64 = 280;
/// The ways the heaps lie from its middle, in thousandths: six round it.
const WAYS: [(i64, i64); 6] = [
    (1000, 0),
    (500, 866),
    (-500, 866),
    (-1000, 0),
    (-500, -866),
    (500, -866),
];
/// Coins, in copper, for each quarter of its size: the least and most. A
/// Giant's 12 quarters make 9 to 24 gold.
const COPPER_A_QUARTER: (u64, u64) = (7_500, 20_000);
/// How much of the coins are gold and silver, in 100 of their worth; the rest
/// is copper, which makes most of the heap to look at.
const GOLD_PERCENT: u64 = 85;
const COPPER_COINS: (u64, u64) = (150, 400);
/// The good things in it: one for this many quarters, and one more at most.
const QUARTERS_A_THING: u64 = 5;
/// How good they are, and how often.
const QUALITIES: [(Quality, u64); 4] = [
    (Quality::Uncommon, 50),
    (Quality::Rare, 35),
    (Quality::Epic, 13),
    (Quality::Legendary, 2),
];

/// Whether this kind sleeps on a hoard, and so sleeps until something wakes it.
pub fn hoards(kind: CreatureKind) -> bool {
    kind == CreatureKind::Dragon
}

impl Spawn {
    /// Whether this one sleeps on a hoard: not a void creature, which leaves
    /// nothing behind (owner), nor a boss, which has its own reasons to be there.
    pub fn has_hoard(&self) -> bool {
        hoards(self.kind) && !self.void && self.boss.is_none()
    }
}

/// What is in one heap.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heap {
    /// Coins by kind and count.
    pub coins: Vec<(ItemKind, u32)>,
    pub things: Vec<(ItemKind, Quality)>,
}

/// A hoard, heap by heap, for one as big as `size`.
pub fn hoard(seed: Seed, size: Size) -> [Heap; WAYS.len()] {
    let mut rng = seed.derive("hoard").rng();
    let quarters = u64::from(size.quarters());
    let (least, most) = COPPER_A_QUARTER;
    let worth = quarters * rng.range_u64(least, most + 1);
    let gold = worth * GOLD_PERCENT / 100 / 10_000;
    let silver = (worth - gold * 10_000) / 100;
    let copper = rng.range_u64(COPPER_COINS.0, COPPER_COINS.1 + 1);
    let mut heaps: [Heap; WAYS.len()] = Default::default();
    let coins = [
        (ItemKind::GoldCoin, gold),
        (ItemKind::SilverCoin, silver),
        (ItemKind::CopperCoin, copper),
    ];
    for (kind, count) in coins {
        let (each, over) = (count / WAYS.len() as u64, count % WAYS.len() as u64);
        let first = rng.range_u64(0, WAYS.len() as u64);
        for (at, heap) in heaps.iter_mut().enumerate() {
            let more = (at as u64 + first) % (WAYS.len() as u64) < over;
            let here = each + u64::from(more);
            if here > 0 {
                heap.coins.push((kind, here as u32));
            }
        }
    }
    let things = quarters / QUARTERS_A_THING + rng.range_u64(0, 2);
    for _ in 0..things {
        let kind = PRIZE_KINDS[rng.range_u64(0, PRIZE_KINDS.len() as u64) as usize];
        let quality = rng.pick_weighted(&QUALITIES);
        let heap = rng.range_u64(0, WAYS.len() as u64) as usize;
        heaps[heap].things.push((kind, quality));
    }
    heaps
}

/// Where each heap lies round `middle`: on the cells round its bed, which are
/// all open (`dragon_lair::has_space`, `wild_den::starts_on`).
pub fn heap_spots(middle: Spot) -> [Spot; WAYS.len()] {
    WAYS.map(|(x, y)| middle.offset(x * HEAPS_OUT / 1000, y * HEAPS_OUT / 1000))
}

#[cfg(test)]
mod tests;
