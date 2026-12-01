//! Waiters' orders, kept per table and never as items (all food and drink
//! virtual, owner): a waiter picks a table with patrons not served lately,
//! takes its order at a free corner, fetches food just inside the kitchen
//! door and drink at the bar's end (behind the bar by its flap), and goes
//! back to that table; then another. With nothing to serve, it waits at its
//! own place.

use shared::inn::Post;
use shared::inn::spots::{BAR_FLAP, BAR_GAP};
use std::collections::VecDeque;

use super::staff::{Stop, Then};
use super::{Folk, SECOND};
use crate::entities::Mob;

/// A table served this lately, in seconds, needs nothing yet.
const SERVED_LATELY: u64 = 90;
/// How long, in seconds: taking the order, fetching, serving, waiting.
const ORDERING: (u64, u64) = (3, 5);
const FETCHING: (u64, u64) = (2, 4);
const SERVING: (u64, u64) = (2, 3);
const WAITING: (u64, u64) = (4, 8);
/// Passing through: no stay at all.
const PASSING: (u64, u64) = (0, 0);
const CHOOSE: i64 = 41;

impl Folk {
    /// A waiter's next order, as stops; waiting at its place if no table
    /// needs serving.
    pub(super) fn order(
        &mut self,
        worker: usize,
        mobs: &[Mob],
        standing: &[(i64, i64)],
        tick: u64,
    ) -> VecDeque<Stop> {
        let home = Stop::at(self.staff[worker].post, WAITING);
        let Some((table, corner)) = self.table_to_serve(worker, mobs, standing, tick) else {
            return VecDeque::from([home]);
        };
        self.staff[worker].table = Some(table);
        let number = self.staff[worker].number as usize;
        let posts = &self.posts;
        let kitchen = posts.kitchen[number % posts.kitchen.len()];
        let bar_end = posts.bar_end[number % posts.bar_end.len()];
        let (front, behind) = flap();
        let mut back = Stop::at(corner, SERVING);
        back.then = Then::Serve(table);
        VecDeque::from([
            Stop::at(corner, ORDERING),
            Stop::at(front, PASSING),
            Stop::at(behind, PASSING),
            Stop::at(kitchen, FETCHING),
            Stop::at(behind, PASSING),
            Stop::at(bar_end, FETCHING),
            back,
        ])
    }

    /// The table waited longest (never served first) of those with a patron
    /// sitting at it, a free corner, no other waiter's order, and not served
    /// lately; not the one it served last. And the corner to stand at.
    fn table_to_serve(
        &self,
        worker: usize,
        mobs: &[Mob],
        standing: &[(i64, i64)],
        tick: u64,
    ) -> Option<(usize, Post)> {
        let ordered: Vec<usize> = self.staff.iter().filter_map(|w| w.table).collect();
        let mut sat_at = vec![false; self.served.len()];
        for seat in mobs.iter().filter_map(|mob| mob.inn?.seated_on()) {
            sat_at[self.seats[seat].table] = true;
        }
        let taken =
            |at: (i64, i64)| standing.contains(&at) || mobs.iter().any(|m| m.position == at);
        let lately = SERVED_LATELY * SECOND;
        let roll = self.roll(CHOOSE + i64::from(self.staff[worker].number), tick);
        (0..self.served.len())
            .filter(|&table| sat_at[table] && !ordered.contains(&table))
            .filter(|&table| Some(table) != self.staff[worker].last_table)
            .filter(|&table| self.served[table].is_none_or(|at| at + lately <= tick))
            .filter_map(|table| {
                let corner = self.posts.corners[table].iter().find(|c| !taken(c.at))?;
                Some((table, *corner))
            })
            .min_by_key(|&(table, _)| {
                let since = self.served[table].map_or(0, |at| at + 1);
                (since, (table as u64).wrapping_mul(roll | 1) % 97)
            })
    }
}

/// The cells either side of the bar's flap: waiters go in and out by it.
fn flap() -> (Post, Post) {
    let (x, y) = BAR_FLAP;
    let front = Post {
        at: (x, y + 1),
        faces: (x, y),
    };
    let behind = Post {
        at: (x, BAR_GAP.y + BAR_GAP.height - 1),
        faces: (x, y),
    };
    (front, behind)
}
