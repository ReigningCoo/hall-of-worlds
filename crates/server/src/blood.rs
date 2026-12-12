//! Blood on levels (combat feedback plan PR 4): every level's spots
//! (`shared::blood::Blood`), kept in memory only, spilled under whoever a
//! sharp blow harms (`spill_struck`), and each player told the spots near
//! them on their level whenever they change or they arrive (`sync`). Faded
//! spots are let go here and by the client alike, so fading needs no word.

use shared::blood::{Blood, bleeds};
use shared::combat::Struck;
use shared::spot::Spot;
use shared::vitals::Points;
use std::collections::BTreeMap;

use crate::storage::SiteId;

mod tell;

pub(crate) use tell::{BloodTold, sync};

/// A level's blood, and how often it has changed.
#[derive(Default)]
struct Pool {
    blood: Blood,
    /// Counted up on every spill, so players know to be told again.
    version: u64,
}

/// The blood on every level of a world, by site and level index.
#[derive(Default)]
pub(crate) struct BloodPools {
    levels: BTreeMap<(SiteId, u32), Pool>,
}

impl BloodPools {
    /// Blood from this much harm at `at` on `level` (site and level index),
    /// `now` (action ticks): the one call for anything that spills blood
    /// (blows here, `spill_struck`; every beat of a bleeding wound).
    pub(crate) fn spill(&mut self, level: (SiteId, u32), at: Spot, harm: Points, now: u64) {
        if harm == Points::ZERO {
            return;
        }
        let pool = self.levels.entry(level).or_default();
        pool.blood.spill(at, harm, now);
        pool.version += 1;
    }

    /// A blow's blood: spilled only when it struck with a cut or a stab.
    pub(crate) fn spill_struck(
        &mut self,
        level: (SiteId, u32),
        at: Spot,
        (harm, struck): (Points, Option<Struck>),
        now: u64,
    ) {
        if struck.is_some_and(|struck| bleeds(struck.damage)) {
            self.spill(level, at, harm, now);
        }
    }

    /// Lets faded spots go, and levels with none left.
    fn age(&mut self, now: u64) {
        self.levels.retain(|_, pool| {
            pool.blood.age(now);
            !pool.blood.is_empty()
        });
    }

    /// A level's spots (the debug API's `server.blood`).
    #[cfg(any(test, feature = "debug-api"))]
    pub(crate) fn spots_on(&self, level: (SiteId, u32)) -> &[shared::blood::BloodSpot] {
        self.on(level).0
    }

    /// A level's spots and its version (0 for none).
    fn on(&self, level: (SiteId, u32)) -> (&[shared::blood::BloodSpot], u64) {
        match self.levels.get(&level) {
            Some(pool) => (pool.blood.spots(), pool.version),
            None => (&[], 0),
        }
    }
}

#[cfg(test)]
mod tests;
