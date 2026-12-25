//! `TimeOwed`: a player's energy, kept so that work under way can be called
//! off without giving back anything else they owe. The server and the client
//! both keep one, by the same rules.

use super::{Energy, HoldOwed};

/// The energy `ticks` of standing still cost at this speed.
pub fn ticks_cost(ticks: u64, speed: u32) -> u32 {
    u32::try_from(ticks.saturating_mul(u64::from(speed))).unwrap_or(u32::MAX)
}

/// How much a player can do now, and how much they could if the work they are
/// at (an ability winding up) had cost nothing. What else they spend
/// meanwhile, being held still too, counts against both, so calling the work
/// off doesn't end it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimeOwed {
    energy: Energy,
    /// Without the last work begun; `None` once it has been called off.
    without_work: Option<Energy>,
    /// What of it is for a spell's paralysis.
    paralysis: HoldOwed,
}

impl TimeOwed {
    /// As `Energy::at`.
    pub fn at(&self, tick: u64, speed: u32) -> i64 {
        self.energy.at(tick, speed)
    }

    /// As `Energy::ready`.
    pub fn ready(&self, tick: u64, speed: u32) -> bool {
        self.energy.ready(tick, speed)
    }

    /// As `Energy::ready_at`.
    pub fn ready_at(&self, tick: u64, speed: u32) -> u64 {
        self.energy.ready_at(tick, speed)
    }

    /// As `Energy::since`.
    pub fn since(&self) -> u64 {
        self.energy.since()
    }

    /// Spends this much at `tick`, on anything but work.
    pub fn spend(&mut self, tick: u64, speed: u32, cost: u32) {
        self.energy.spend(tick, speed, cost);
        if let Some(without) = &mut self.without_work {
            without.spend(tick, speed, cost);
        }
    }

    /// Held still for `ticks` from `tick`.
    pub fn hold(&mut self, tick: u64, speed: u32, ticks: u64) {
        self.spend(tick, speed, ticks_cost(ticks, speed));
    }

    /// Held still by a spell's paralysis for `ticks` from `tick`: the one hold
    /// that can be let go of early.
    pub fn paralyse(&mut self, tick: u64, speed: u32, ticks: u64) {
        let cost = self.paralysis.hold(tick, speed, ticks);
        self.spend(tick, speed, cost);
    }

    /// A paralysis with `before` ticks still to go at `tick` is to end
    /// `sooner` ticks earlier: what was taken for those comes back, whatever
    /// their speed was then.
    pub fn let_go(&mut self, tick: u64, speed: u32, (before, sooner): (u64, u64)) {
        let cost = self.paralysis.let_go(tick, speed, (before, sooner));
        self.energy.give_back(tick, speed, cost);
        if let Some(without) = &mut self.without_work {
            without.give_back(tick, speed, cost);
        }
    }

    /// Begins work costing this much at `tick`, which can be called off.
    pub fn work(&mut self, tick: u64, speed: u32, cost: u32) {
        self.energy.settle(tick, speed);
        self.without_work = Some(self.energy);
        self.energy.spend(tick, speed, cost);
    }

    /// As `Energy::settle`.
    pub fn settle(&mut self, tick: u64, speed: u32) {
        self.spend(tick, speed, 0);
        self.paralysis.settle(tick, speed);
    }

    /// The work is called off before it was done: what is still owed for it
    /// comes back but for `penalty`, and nothing else does. Called off
    /// already, or with less than that owed, nothing changes.
    pub fn call_off(&mut self, tick: u64, speed: u32, penalty: u32) {
        let Some(without) = self.without_work.take() else {
            return;
        };
        let left = without.at(tick, speed).min(0) - i64::from(penalty);
        if left > self.energy.at(tick, speed) {
            self.energy = Energy {
                energy: left,
                at: tick,
            };
        }
    }

    /// Nothing is owed any more, for anything: they died.
    pub fn forgive(&mut self, tick: u64, speed: u32) {
        *self = Self {
            energy: Energy {
                energy: self.energy.at(tick, speed).max(0),
                at: tick,
            },
            without_work: None,
            paralysis: HoldOwed::default(),
        };
    }
}

#[cfg(test)]
#[path = "owed_tests.rs"]
mod tests;
