//! Minding the staff each tick: each walks to its next stop, faces what is
//! there for a while, and moves on; with nothing left to do, it is given its
//! next errand (`errands.rs`), always ending back at its own place.

use shared::spot::Spot;

use super::staff::Then;
use super::{Folk, SECOND};
use crate::entities::{Doing, Population};

/// Rolls for how long staff stay, one each.
const STAY: i64 = 30;
/// Times it sets off for a stop before making do where it is: next to it
/// (someone is standing on it), or anywhere at all (it can't get there).
const NEAR_AFTER: u8 = 2;
const GIVE_UP_AFTER: u8 = 4;
/// Seconds walking before it counts as held up.
const STUCK_AFTER: u64 = 12;

impl Folk {
    /// Moves every one of the staff on who has finished what they were doing.
    pub(super) fn work(&mut self, population: &mut Population, standing: &[(i64, i64)], tick: u64) {
        for worker in 0..self.staff.len() {
            let id = self.staff[worker].id;
            let Some(index) = population.mobs.iter().position(|mob| mob.id == id) else {
                continue;
            };
            if self.staff[worker].held.is_some_and(|held| held > tick) {
                continue;
            }
            match population.mobs[index].doing {
                Doing::Idle => {}
                // Held up (in a doorway, or by someone coming the other way):
                // it stops, and sets off again or makes do (below).
                Doing::GoingHome { since } if tick.saturating_sub(since) > STUCK_AFTER * SECOND => {
                    population.mobs[index].doing = Doing::Idle;
                }
                _ => continue,
            }
            if let Some(until) = self.staff[worker].until {
                if until > tick {
                    continue;
                }
                self.leave_stop(worker, tick);
            }
            if self.staff[worker].stops.is_empty() {
                let stops = self.errand(worker, &population.mobs, standing, tick);
                self.staff[worker].stops = stops;
            }
            let Some(stop) = self.staff[worker].stops.front().copied() else {
                continue;
            };
            let at = population.mobs[index].position;
            let (x, y) = (at.0 - stop.post.at.0, at.1 - stop.post.at.1);
            let tries = self.staff[worker].tries;
            let near = x.abs() <= 1 && y.abs() <= 1;
            let there = (x, y) == (0, 0);
            if there || (near && tries >= NEAR_AFTER) || tries >= GIVE_UP_AFTER {
                if stop.then == Then::GoUp {
                    // Up the stairs only if on them and nobody is up there.
                    self.staff[worker].stops.pop_front();
                    self.staff[worker].tries = 0;
                    if there {
                        self.went_up(population, id, tick);
                    }
                    continue;
                }
                let mob = &mut population.mobs[index];
                mob.face(Spot::middle_of(stop.post.faces));
                let roll = tick + u64::from(self.staff[worker].number) * SECOND;
                let stay = self.after(STAY, roll, stop.stay) - roll;
                let worker = &mut self.staff[worker];
                worker.tries = 0;
                worker.until = Some(tick + stay);
            } else {
                self.staff[worker].tries += 1;
                population.mobs[index].walk_to(stop.post.at, tick);
                population.wake(id, tick);
            }
        }
    }

    /// Done at the first stop: a waiter back at its table has served it; a
    /// cleaner has cleared its cell.
    fn leave_stop(&mut self, worker: usize, tick: u64) {
        let worker = &mut self.staff[worker];
        worker.until = None;
        let Some(stop) = worker.stops.pop_front() else {
            return;
        };
        match stop.then {
            Then::Serve(table) => {
                self.served[table] = Some(tick);
                worker.last_table = Some(table);
                worker.table = None;
            }
            Then::Clear(cell) => self.clear_at(cell, tick),
            Then::Nothing | Then::GoUp => {}
        }
    }
}
