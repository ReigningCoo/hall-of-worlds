//! What each of the staff does next, always ending back at its own place:
//! a cook works at its station, now and then fetching from another station,
//! a worktable or the stores; a barkeep serves along its stretch of the
//! counter and goes to the racks behind it ("pouring"); a waiter takes a
//! table's order (`waiter.rs`); a cleaner clears mess and what is left lying,
//! now and then going upstairs (`cleaner.rs`).

use std::collections::VecDeque;

use super::staff::Stop;
use super::{Folk, Job};
use crate::entities::Mob;

/// How long, in seconds: at its own place, at another station or rack, and
/// serving at another cell of the counter.
const AT_HOME: (u64, u64) = (10, 25);
const FETCHING: (u64, u64) = (3, 6);
const SERVING: (u64, u64) = (4, 10);
const PLAN: i64 = 31;

impl Folk {
    /// The next errand for one of the staff, as stops.
    pub(super) fn errand(
        &mut self,
        worker: usize,
        mobs: &[Mob],
        standing: &[(i64, i64)],
        tick: u64,
    ) -> VecDeque<Stop> {
        let (job, number) = (self.staff[worker].job, self.staff[worker].number);
        let roll = self.roll(PLAN + i64::from(number), tick);
        let home = Stop::at(self.staff[worker].post, AT_HOME);
        let pick = |list: &[shared::inn::Post]| {
            (!list.is_empty()).then(|| list[(roll / 4) as usize % list.len()])
        };
        let away = match job {
            Job::Waiter => return self.order(worker, mobs, standing, tick),
            Job::Cleaner => return self.tidy(worker, mobs, tick),
            Job::Cook if roll.is_multiple_of(2) => {
                let owned: Vec<_> = self.staff.iter().map(|w| w.post).collect();
                let others: Vec<_> = (self.posts.stations.iter())
                    .chain(&self.posts.worktables)
                    .chain(&self.posts.stores)
                    .filter(|post| !owned.contains(post))
                    .copied()
                    .collect();
                pick(&others).map(|post| Stop::at(post, FETCHING))
            }
            Job::Barkeep => match roll % 3 {
                1 => pick(&self.staff[worker].stretch).map(|post| Stop::at(post, SERVING)),
                2 => pick(&self.staff[worker].racks).map(|post| Stop::at(post, FETCHING)),
                _ => None,
            },
            Job::Cook => None,
        };
        away.into_iter().chain([home]).collect()
    }
}
