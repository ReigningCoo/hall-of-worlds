//! Sneaking, searching and detecting traps (`Ability::Sneak`,
//! `Ability::Search`, `Ability::DetectTraps`: toggles that turn each other
//! off): on, a player's moves on a level take at least
//! `energy::SNEAK_TICKS_PER_CELL` a cell's width; and the pace they have kept
//! lately, which Sneaking is learned at only when slow enough.

use shared::ability::Ability;
use shared::energy::{SNEAK_TICKS_PER_CELL, sneak_move_energy};
use shared::protocol::ServerMessage;
use std::collections::VecDeque;

use crate::connections::Client;

/// How far back the pace is measured: a minute of action ticks.
const PACE_TICKS: u64 = 60 * 20;

/// Whether a player sneaks or searches, and when their recent steps on levels
/// were taken.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sneak {
    pub(crate) on: bool,
    /// Search is on (hidden pois plan PR 3): never with `on`.
    pub(crate) searching: bool,
    /// Detect Traps is on (traps plan PR 6): never with the other two.
    pub(crate) detecting: bool,
    /// The last whole second of action ticks looked about in (`keep_search`).
    pub(crate) searched_to: u64,
    /// Last told a mob is Alert to or Aware of them (`entities::tell_alerts`).
    told_alert: bool,
    /// The ticks of steps within `PACE_TICKS`, oldest first, with the cells each
    /// covered.
    steps: VecDeque<(u64, u32)>,
}

impl Sneak {
    /// Notes a step of `cells` at `now`: whether the pace over the last minute,
    /// this step included, is a sneaking one (no quicker than a cell every
    /// `SNEAK_TICKS_PER_CELL`).
    pub(crate) fn stepped(&mut self, now: u64, cells: u32) -> bool {
        while self
            .steps
            .front()
            .is_some_and(|&(at, _)| at + PACE_TICKS < now)
        {
            self.steps.pop_front();
        }
        // The time since the oldest step kept, against the cells walked since.
        let since = self.steps.front().map_or(u64::MAX, |&(at, _)| now - at);
        let walked: u32 = self.steps.iter().map(|&(_, cells)| cells).sum();
        self.steps.push_back((now, cells));
        since >= u64::from(walked) * u64::from(SNEAK_TICKS_PER_CELL)
    }
}

impl Client {
    /// Turns a toggle (Sneak, Search or Detect Traps) on or off, telling the
    /// client. `false` if it has gone.
    pub(crate) fn toggle(&mut self, ability: Ability) -> bool {
        match ability {
            Ability::Search => self.toggle_search(),
            Ability::DetectTraps => {
                let on = !self.learning.sneak.detecting;
                self.set_toggles([false, false, on])
            }
            _ => self.toggle_sneak(),
        }
    }

    /// Turns sneaking on or off, and searching off with it on, telling the
    /// client. `false` if it has gone.
    pub(crate) fn toggle_sneak(&mut self) -> bool {
        let on = !self.learning.sneak.on;
        self.set_toggles([on, false, false])
    }

    /// Turns searching on or off, and sneaking off with it on (owner,
    /// 2026-12-09), telling the client. `false` if it has gone.
    pub(crate) fn toggle_search(&mut self) -> bool {
        let on = !self.learning.sneak.searching;
        self.set_toggles([false, on, false])
    }

    /// Sets sneaking, searching and detecting traps, telling the client of
    /// each that changed.
    pub(in crate::connections) fn set_toggles(
        &mut self,
        [sneaking, searching, detecting]: [bool; 3],
    ) -> bool {
        let sneak = &mut self.learning.sneak;
        let was = [sneak.on, sneak.searching, sneak.detecting];
        sneak.on = sneaking;
        sneak.searching = searching;
        sneak.detecting = detecting;
        bevy::log::debug!("Sneaking {sneaking}, searching {searching}, detecting {detecting}");
        (was[0] == sneaking || self.link.send(&ServerMessage::Sneaking(None, sneaking)))
            && (was[1] == searching || self.link.send(&ServerMessage::Searching(searching)))
            && (was[2] == detecting || self.link.send(&ServerMessage::DetectingTraps(detecting)))
    }

    /// Whether they are sneaking now.
    pub(crate) fn sneaking(&self) -> bool {
        self.learning.sneak.on
    }

    /// Whether they are searching now.
    pub(crate) fn searching(&self) -> bool {
        self.learning.sneak.searching
    }

    /// Whether Detect Traps is on now.
    pub(crate) fn detecting_traps(&self) -> bool {
        self.learning.sneak.detecting
    }

    /// What a move on a level costing `cost` and `fine` long
    /// (`Spot::fine_distance`) takes:
    /// no quicker than a sneaking pace while sneaking, searching or
    /// detecting traps.
    pub(super) fn sneak_cost(&self, cost: u32, fine: u64) -> u32 {
        if self.sneaking() || self.searching() || self.detecting_traps() {
            sneak_move_energy(cost, fine, self.speed)
        } else {
            cost
        }
    }

    /// Tells the client whether a mob is Alert to or Aware of them, if that
    /// changed (mob behaviour plan PR 7, for the sneaking eye).
    pub(crate) fn tell_mob_alert(&mut self, alerted: bool) {
        if self.learning.sneak.told_alert != alerted {
            self.learning.sneak.told_alert = alerted;
            self.link.send(&ServerMessage::MobAlert(alerted));
        }
    }
}

#[cfg(test)]
mod tests;
