//! Time for doing things. See `docs/context/shared/energy.md`.
//!
//! A creature gains its speed in energy every tick. It can act with 0 or more,
//! and acting spends the action's cost, which can take it below 0: a dearer action
//! means a longer wait for the next, and a faster creature acts more often.
//!
//! Nothing touches a creature between actions. Only its energy and the tick that
//! was correct at are stored, and the formula gives it at any other tick, so a
//! thousand creatures with nothing to do cost nothing, and time away only refills
//! them.

use serde::{Deserialize, Serialize};

use crate::movement::step_cost;

mod hold_owed;
mod owed;

pub use hold_owed::HoldOwed;
pub use owed::{TimeOwed, ticks_cost};

/// How many ticks of action time pass in a second. The server's ticks, and what
/// the client counts for itself.
pub const ACTION_TICKS_PER_SECOND: f64 = 20.0;

/// What an ordinary creature gains per tick. With these costs, it walks 4 cells a
/// second in a site and 15 points a second on the world map.
pub const NORMAL_SPEED: u32 = 210;

/// Other actions in a site (stairs, dressing, moving things between containers) cost
/// this many times a world map point's energy, the scales being so different.
pub const SITE_SCALE: u32 = 5;

/// A step in a site costs this many times a world map step: 4 cells a second at
/// `NORMAL_SPEED`, slow enough that something coming round a corner can be seen
/// before it is beside you. Tweak to change the pace inside sites.
pub const SITE_STEP_SCALE: u32 = 15;

/// A step on the world map takes this many times its cost
/// (`movement::world_step_time`): 15 points a second at `NORMAL_SPEED`, so
/// spread World Gates are minutes apart (owner, 2026-12-17). Routes go by the
/// cost alone. Tweak to change the pace on the world map.
pub const WORLD_STEP_SCALE: u32 = 4;

/// World map points a second walked on flat ground at `NORMAL_SPEED` (what the
/// client paces click travel by).
pub const WORLD_POINTS_PER_SECOND: f64 = NORMAL_SPEED as f64 * ACTION_TICKS_PER_SECOND
    / (crate::movement::STRAIGHT_COST * WORLD_STEP_SCALE) as f64;

/// Cells a second walked in a site at `NORMAL_SPEED` (what the client paces click
/// travel by).
pub const SITE_CELLS_PER_SECOND: f64 = NORMAL_SPEED as f64 * ACTION_TICKS_PER_SECOND
    / (crate::movement::STRAIGHT_COST * SITE_STEP_SCALE) as f64;

/// Taking stairs or going into or out of a site: two straight steps' worth.
pub const CHANGE_MAP_COST: u32 = 2 * 70 * SITE_SCALE;

/// How much a step in a site costs: its distance.
pub fn site_step_cost(from: (i64, i64), to: (i64, i64)) -> u32 {
    step_cost(from, to) * SITE_STEP_SCALE
}

/// How much a move on a level from `from` to `to` (in units) costs by its
/// length alone: the same as `site_step_cost` for a step between two cells'
/// middles, and in proportion for any other.
pub fn site_move_cost(from: crate::spot::Spot, to: crate::spot::Spot) -> u32 {
    level_move_energy(from.fine_distance(to))
}

/// The energy a move on a level takes that costs `fine` of walking on flat
/// open ground, in `spot::FINE` parts of a unit (`movement::LevelWay::fine_cost`):
/// a cell's width is a straight step's `site_step_cost`. Rounded up, so a way
/// walked in many short moves is never cheaper than in one.
pub fn level_move_energy(fine: u64) -> u32 {
    let step = u64::from(crate::movement::STRAIGHT_COST * SITE_STEP_SCALE);
    let energy = fine.saturating_mul(step).div_ceil(FINE_SPAN);
    u32::try_from(energy).unwrap_or(u32::MAX)
}

/// A cell's width in `spot::FINE` parts of a unit.
const FINE_SPAN: u64 = crate::spot::CELL_SPAN as u64 * crate::spot::FINE;

/// The energy a move `fine` long (in `spot::FINE` parts of a unit) takes while
/// sneaking, costing `cost` otherwise: no quicker than `SNEAK_TICKS_PER_CELL`
/// a cell's width, rounded up.
pub fn sneak_move_energy(cost: u32, fine: u64, speed: u32) -> u32 {
    let pace = u64::from(speed) * u64::from(SNEAK_TICKS_PER_CELL);
    let least = fine.saturating_mul(pace).div_ceil(FINE_SPAN);
    cost.max(u32::try_from(least).unwrap_or(u32::MAX))
}

/// A move on a level costing `cost`, made `per_mille` as costly: more while
/// Defend recharges with a shield held (`Stat::MoveCost`,
/// `Sheet::move_cost_per_mille`; shields plan PR 5), or by squeezing
/// (`Passage::squeeze_per_mille`). Rounded up, and never free.
pub fn paced_move(cost: u32, per_mille: u64) -> u32 {
    let paced = (u64::from(cost) * per_mille).div_ceil(1000);
    paced.clamp(1, u64::from(u32::MAX)) as u32
}

/// Ticks a cell takes at least while sneaking (`ability::Ability::Sneak`): one
/// every 2 seconds, the pace Sneaking is learned at (owner, 2026-11-08: to tweak
/// once the movement skills are done).
pub const SNEAK_TICKS_PER_CELL: u32 = 2 * ACTION_TICKS_PER_SECOND as u32;

/// A second's worth of energy at `NORMAL_SPEED`.
const SECOND: u32 = NORMAL_SPEED * ACTION_TICKS_PER_SECOND as u32;

/// How much putting on or taking off something this heavy costs: plate takes
/// longer than a hat.
pub fn dressing_cost(grams: u32) -> u32 {
    /// A ring's worth, whatever it weighs: half a second (owner, 2026-11-09, from
    /// a real one; to tweak).
    const AT_LEAST: u32 = SECOND / 2;
    AT_LEAST + grams / 10
}

/// How much drawing a weapon this heavy from a sheath, scabbard or frog hung
/// at the belt costs, or putting it back (leatherwork plan PR 2, Claude's
/// default for the owner to change): half of taking it from anywhere else
/// (`dressing_cost`), as it is kept to hand.
pub fn drawing_cost(grams: u32) -> u32 {
    dressing_cost(grams) / 2
}

/// What more it costs to get at something worn under this much (owner,
/// 2026-11-09): a second, and four and a half more for every kilogram on top, so
/// a ring takes about 2 s under gloves and over 5 s under gauntlets. To tweak.
pub fn covered_cost(grams_over: u32) -> u32 {
    /// Tenths of a second per kilogram on top.
    const TENTHS_PER_KG: u64 = 45;
    let weight = grams_over as u64 * SECOND as u64 * TENTHS_PER_KG / 10_000;
    SECOND.saturating_add(u32::try_from(weight).unwrap_or(u32::MAX))
}

/// How much moving something this heavy from one container to another costs: 10 kg
/// takes a twelfth of a second at `NORMAL_SPEED`. Nothing is quite free. To depend
/// on stats, later.
pub fn handling_cost(grams: u32) -> u32 {
    const GRAMS_PER_STEP: u64 = 10_000;
    let step = (70 * SITE_SCALE) as u64;
    (grams as u64 * step).div_ceil(GRAMS_PER_STEP) as u32
}

/// What putting something into a bag or taking it out costs besides its
/// handling (durability plan PR 4, Claude's first guess): a quarter of a
/// second at `percent` 100, longer as the bag wears (`durability`'s
/// `bag_percent`, up to 400).
pub fn bag_cost(percent: u32) -> u32 {
    SECOND / 4 * percent / 100
}

/// How much energy something has, and the tick that was correct at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Energy {
    energy: i64,
    at: u64,
}

impl Energy {
    /// How much it has at `tick`, at this speed. Stops just under a tick's worth,
    /// so waiting saves nothing up, but fast creatures lose no fractions of a tick.
    pub fn at(&self, tick: u64, speed: u32) -> i64 {
        let gained = tick.saturating_sub(self.at).saturating_mul(speed as u64);
        let gained = i64::try_from(gained).unwrap_or(i64::MAX);
        self.energy
            .saturating_add(gained)
            .min(speed.max(1) as i64 - 1)
    }

    pub fn ready(&self, tick: u64, speed: u32) -> bool {
        self.at(tick, speed) >= 0
    }

    /// Spends this much at `tick`.
    pub fn spend(&mut self, tick: u64, speed: u32, cost: u32) {
        self.energy = self.at(tick, speed) - cost as i64;
        self.at = tick;
    }

    /// Gives back this much of what is owed at `tick`, never more than that.
    pub fn give_back(&mut self, tick: u64, speed: u32, amount: u32) {
        let now = self.at(tick, speed);
        self.energy = now.saturating_add(i64::from(amount)).min(now.max(0));
        self.at = tick;
    }

    /// Records what it has now, for when the speed is about to change: the time
    /// before now went at this speed.
    pub fn settle(&mut self, tick: u64, speed: u32) {
        self.spend(tick, speed, 0);
    }

    /// The tick it was last worked out at (spent or settled): asking about an
    /// earlier one counts nothing gained since, so a queue served at past
    /// ticks starts here at the earliest.
    pub fn since(&self) -> u64 {
        self.at
    }

    /// The first tick at or after `tick` when it can act, at this speed.
    pub fn ready_at(&self, tick: u64, speed: u32) -> u64 {
        let now = self.at(tick, speed);
        if now >= 0 {
            return tick;
        }
        tick + (-now as u64).div_ceil(speed.max(1) as u64)
    }
}

#[cfg(test)]
mod tests;
