//! The Way Inn's folk (inn folk plan, `docs/context/design/way-inn.md`): its
//! patrons, staff (`staff.rs`) and cleaners (`cleaner.rs`), the mess
//! patrons leave (`mess.rs`), and Garrick Tailor, the innkeeper
//! (`garrick.rs`, `keeper.rs`), who also welcomes new characters in their
//! room upstairs (`welcome.rs`). About 7 patrons to every 10 seats on an
//! instance's ground floor,
//! of every playable kind in plain clothes, standing at their seats facing
//! their tables (no seated pose yet), turning to whoever at their table is
//! talking; now and then one moves to another table, comes in through the
//! entrance, leaves by it, or goes upstairs for a while (vanishing at the
//! stairs). Never saved, as instances aren't.
//!
//! Each is a mob (`entities::inn_mob`) with an `InnRole`, kept out of
//! everything mobs otherwise do (`Mob::peaceful`): the inn minds them here,
//! once a tick before the mobs run (`run_folk`), and they walk as mobs going
//! home do, closing doors behind them. Seated ones are at rest, so cost
//! nothing.

use shared::inn::{Seat, StaffPosts};
use shared::rng::Seed;
use std::collections::BTreeMap;

use crate::entities::Mob;
use crate::storage::SiteId;

mod cleaner;
mod comings;
mod duties;
mod errands;
mod garrick;
mod hold;
mod keeper;
mod mess;
mod patron;
mod role;
mod run;
mod seating;
mod staff;
mod talk;
mod tidy;
mod uniform;
mod waiter;
mod welcome;

pub(crate) use hold::{TALKED_TO, TRADING, hold_staff};
pub(crate) use patron::populate_folk;
pub(crate) use role::{Aim, InnRole, Job};
pub(crate) use run::{Standing, run_folk};
pub(crate) use tidy::share_inn_mess;
pub(crate) use welcome::{Player, greet_in_room, run_welcomes, tell_welcomes, tutorial_read};

/// Ticks a second (`ActionClock`).
const SECOND: u64 = 20;

/// Every open instance's folk, by level (only ground floors have any), and
/// new characters' welcomes, by player (`welcome.rs`).
#[derive(Debug, Default)]
pub(crate) struct InnFolks(
    pub(crate) BTreeMap<(SiteId, u32), Folk>,
    pub(crate) BTreeMap<shared::id::Id, welcome::Welcome>,
);

/// One level's folk: what is not kept on its mobs.
#[derive(Debug)]
pub(crate) struct Folk {
    /// Everything rolled for them comes from this.
    seed: Seed,
    /// The level's seats, those behind a door (in private rooms: never for
    /// patrons without hands to open it), and how many patrons it should
    /// have.
    seats: Vec<Seat>,
    behind_door: Vec<bool>,
    target: usize,
    /// When each table (`Seat::table`) next has someone else talking.
    next_talk: Vec<u64>,
    /// When a patron next moves to another table, and when one next comes in
    /// or leaves.
    next_move: u64,
    next_coming: u64,
    /// Patrons made so far: the next one's number.
    made: u32,
    /// Those upstairs, and when each comes back down.
    upstairs: Vec<(u64, Mob)>,
    /// Where the staff stand and go, the staff, and when each table was last
    /// served (`None`: never).
    posts: StaffPosts,
    staff: Vec<staff::Worker>,
    served: Vec<Option<u64>>,
    /// The cleaners' work: mess, things lying, trips upstairs.
    tidy: cleaner::Tidying,
    /// The innkeeper (`keeper.rs`).
    keeper: Option<keeper::Keeper>,
}

impl Folk {
    /// A number rolled from the folk's seed for `what` at `tick`.
    fn roll(&self, what: i64, tick: u64) -> u64 {
        self.seed.at(&[what, tick as i64])
    }

    /// A tick from `low` to `high` seconds after `tick`, rolled for `what`.
    fn after(&self, what: i64, tick: u64, (low, high): (u64, u64)) -> u64 {
        let span = (high - low) * SECOND + 1;
        tick + low * SECOND + self.roll(what, tick) % span
    }
}

#[cfg(test)]
mod cleaner_tests;
#[cfg(test)]
mod garrick_tests;
#[cfg(test)]
mod staff_tests;
#[cfg(test)]
mod tests;
