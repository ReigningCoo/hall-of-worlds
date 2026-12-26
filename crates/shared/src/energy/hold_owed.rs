//! `HoldOwed`: how much of what someone owes is for a paralysis, which gives
//! back what is left of it when it is dispelled or cut short.

use super::{Energy, ticks_cost};

/// The energy taken for a paralysis and not gained back yet, counted apart
/// from anything else owed. It is what was taken, whatever their speed has
/// become since: kept up with `settle` when that changes, as `Energy` is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoldOwed(Energy);

impl HoldOwed {
    /// How much is still owed for it at `tick`.
    fn owed(&self, tick: u64, speed: u32) -> u64 {
        self.0.at(tick, speed).min(0).unsigned_abs()
    }

    /// Paralysed for `ticks` more from `tick`: the energy to spend for them.
    pub fn hold(&mut self, tick: u64, speed: u32, ticks: u64) -> u32 {
        let cost = ticks_cost(ticks, speed);
        let owed = i64::try_from(self.owed(tick, speed)).unwrap_or(i64::MAX);
        self.0 = Energy {
            energy: (-owed).saturating_sub(i64::from(cost)),
            at: tick,
        };
        cost
    }

    /// Let go of at `tick`, `sooner` ticks earlier than the `before` that were
    /// still to go: the energy to give back, their share of what is owed.
    pub fn let_go(&mut self, tick: u64, speed: u32, (before, sooner): (u64, u64)) -> u32 {
        if before == 0 {
            return 0;
        }
        let owed = u128::from(self.owed(tick, speed));
        let back = owed * u128::from(sooner.min(before)) / u128::from(before);
        let back = u32::try_from(back).unwrap_or(u32::MAX);
        self.0.give_back(tick, speed, back);
        back
    }

    /// As `Energy::settle`.
    pub fn settle(&mut self, tick: u64, speed: u32) {
        self.0.settle(tick, speed);
    }
}

#[cfg(test)]
#[path = "hold_owed_tests.rs"]
mod tests;
