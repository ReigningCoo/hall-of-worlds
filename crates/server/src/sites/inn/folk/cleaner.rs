//! The cleaners (inn folk plan PR 3): each walks to the nearest mess mark or
//! thing left lying on the ground floor that the other isn't already going
//! to, stays a few seconds and clears it (`clear_at`); with nothing to clear
//! it waits at its place. Every few minutes one goes up the stairs to "clean
//! the rooms", only while no player is upstairs: it vanishes there and comes
//! back down a few minutes later, doing nothing up there (owner,
//! 2026-11-30).

use shared::inn::Post;
use shared::inn::spots::STAIRS;
use std::collections::VecDeque;

use super::staff::{Stop, Then};
use super::{Folk, SECOND};
use crate::entities::{Mob, Population};

/// How long, in seconds: clearing a cell, and waiting at its place.
const CLEARING: (u64, u64) = (3, 6);
const WAITING: (u64, u64) = (5, 10);
/// How often one goes upstairs, and how long it stays, in seconds.
pub(super) const UP_EVERY: (u64, u64) = (180, 360);
const UP_FOR: (u64, u64) = (120, 240);
const UP: i64 = 51;
const BACK: i64 = 52;

/// What the cleaners have to do and where they are, kept with the folk.
#[derive(Debug, Default)]
pub(super) struct Tidying {
    /// The mess on the floor, and a number changed whenever it changes
    /// (never the same for another instance's), to know whom to tell.
    pub(super) mess: Vec<shared::inn::MessMark>,
    pub(super) version: u64,
    /// The cells with things lying on them now (set each tick), and those
    /// cleared since, to take away (`tidy.rs`).
    pub(super) bags: Vec<(i64, i64)>,
    pub(super) cleared: Vec<(i64, i64)>,
    /// When one next goes upstairs; the one up there, and when it comes back.
    pub(super) next_up: u64,
    pub(super) up: Option<(u64, Mob)>,
    /// A player is upstairs in this instance now (set each tick).
    pub(super) players_up: bool,
}

impl Folk {
    /// A cleaner's next errand: up the stairs if it is time, else the nearest
    /// cell to clear, else waiting at its place.
    pub(super) fn tidy(&mut self, worker: usize, mobs: &[Mob], tick: u64) -> VecDeque<Stop> {
        let home = Stop::at(self.staff[worker].post, WAITING);
        let id = self.staff[worker].id;
        let Some(at) = mobs.iter().find(|mob| mob.id == id).map(|mob| mob.position) else {
            return VecDeque::from([home]);
        };
        let going_up = (self.staff.iter()).any(|w| w.stops.iter().any(|s| s.then == Then::GoUp));
        let tidy = &self.tidy;
        if tick >= tidy.next_up && tidy.up.is_none() && !going_up && !tidy.players_up {
            self.tidy.next_up = self.after(UP, tick, UP_EVERY);
            let stairs = Post {
                at: STAIRS,
                faces: STAIRS,
            };
            let mut up = Stop::at(stairs, (0, 0));
            up.then = Then::GoUp;
            return VecDeque::from([up]);
        }
        let taken: Vec<(i64, i64)> = (self.staff.iter())
            .flat_map(|w| w.stops.iter())
            .filter_map(|stop| match stop.then {
                Then::Clear(cell) => Some(cell),
                _ => None,
            })
            .collect();
        let mess = self.tidy.mess.iter().map(|mark| mark.at);
        let nearest = (mess.chain(self.tidy.bags.iter().copied()))
            .filter(|cell| !taken.contains(cell))
            .min_by_key(|&(x, y)| ((x - at.0).abs().max((y - at.1).abs()), (x, y)));
        let Some(cell) = nearest else {
            return VecDeque::from([home]);
        };
        let mut clear = Stop::at(
            Post {
                at: cell,
                faces: cell,
            },
            CLEARING,
        );
        clear.then = Then::Clear(cell);
        VecDeque::from([clear])
    }

    /// A cleaner on the stairs goes up for a while, unless a player is up
    /// there now.
    pub(super) fn went_up(&mut self, population: &mut Population, id: shared::id::Id, tick: u64) {
        if self.tidy.players_up || self.tidy.up.is_some() {
            return;
        }
        if let Some(cleaner) = population.take_mob(id) {
            let back = self.after(BACK, tick, UP_FOR);
            self.tidy.up = Some((back, cleaner));
        }
    }

    /// The cleaner upstairs comes back down the stairs once its time is up
    /// and they are clear, and carries on.
    pub(super) fn come_down(
        &mut self,
        population: &mut Population,
        standing: &[(i64, i64)],
        tick: u64,
    ) {
        let Some((back, _)) = self.tidy.up else {
            return;
        };
        let mobs = &population.mobs;
        let clear = !standing.contains(&STAIRS) && mobs.iter().all(|m| m.position != STAIRS);
        if back > tick || !clear {
            return;
        }
        let Some((_, mut cleaner)) = self.tidy.up.take() else {
            return;
        };
        cleaner.put(STAIRS);
        if let Some(worker) = self.staff.iter_mut().find(|w| w.id == cleaner.id) {
            worker.stops.clear();
            worker.until = None;
            worker.tries = 0;
        }
        population.add_mob(cleaner, tick);
        // The next trip is counted from coming back.
        self.tidy.next_up = self.tidy.next_up.max(tick + UP_EVERY.0 * SECOND);
    }
}
