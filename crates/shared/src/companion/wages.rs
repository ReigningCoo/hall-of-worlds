//! A hireling's wage day by day and its share of coins picked up
//! (companions plan PR 11). The server counts game minutes while its owner
//! plays (`work`), pays what is due each whole day from the coins its owner
//! carries (`due`, then `paid`), and lowers its morale when it can't
//! (`missed`). Coins picked up while it is with its owner give it a share
//! (`shares_of`), owed until the next day's wage.

use super::morale_rules::MISSED_WAGE;
use super::{Companion, CompanionKind, MOST_SHARE};
use crate::companion::board::DAY_MINUTES;

impl Companion {
    /// Whether it is paid a wage: hirelings, not pets or escortees (whom the
    /// quest pays).
    pub fn is_paid(&self) -> bool {
        self.kind == CompanionKind::Hireling && self.pay.wage > 0
    }

    /// Counts `minutes` of game time worked: the whole days now due, each to
    /// be paid (`due`) or missed. Nothing for those not paid.
    pub fn work(&mut self, minutes: u32) -> u32 {
        if !self.is_paid() {
            return 0;
        }
        let worked = u64::from(self.worked) + u64::from(minutes);
        let days = worked / DAY_MINUTES;
        self.worked = (worked % DAY_MINUTES) as u32;
        days.min(u64::from(u32::MAX)) as u32
    }

    /// What a day's pay comes to in copper: the wage (half, a retainer,
    /// while kept at The Way Inn: `at_inn`) and the share owed.
    pub fn due(&self, at_inn: bool) -> u64 {
        let wage = match at_inn {
            true => self.pay.retainer(),
            false => self.pay.wage,
        };
        u64::from(wage) + self.owed_share
    }

    /// The day's pay was handed over: the share owed is settled.
    pub fn paid(&mut self) {
        self.owed_share = 0;
    }

    /// The day's pay couldn't be found: morale falls by `MISSED_WAGE`; the
    /// share stays owed.
    pub fn missed(&mut self) {
        self.morale.fall(MISSED_WAGE);
    }

    /// Its share of coins picked up, owed until the next day's wage.
    pub fn owe_share(&mut self, copper: u64) {
        self.owed_share = self.owed_share.saturating_add(copper);
    }
}

/// How `coins` picked up are shared among hirelings agreeing to `shares`
/// (percent each), in order: each its share of the whole, rounded down, no
/// more than is left (so several never take more than was picked up).
pub fn shares_of(coins: u64, shares: &[u8]) -> Vec<u64> {
    let mut left = coins;
    let mut each = Vec::with_capacity(shares.len());
    for &share in shares {
        let part = (coins * u64::from(share.min(MOST_SHARE)) / 100).min(left);
        left -= part;
        each.push(part);
    }
    each
}
