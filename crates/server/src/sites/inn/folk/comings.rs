//! Patrons moving about: one now and then to a free seat at another table,
//! and every minute or two one coming in through the entrance door or one
//! leaving by it (or going upstairs for a while instead), keeping their
//! count near its target.

use shared::door::{Side, Swing};
use shared::id::Id;
use shared::inn::spots::{ENTRANCE, STAIRS};

use super::patron::{COMING, MOVE, make_patron};
use super::{Aim, Folk, InnRole};
use crate::ServerWorld;
use crate::entities::{Mob, Opened, Population};
use crate::storage::SiteId;

/// How often one moves to another table, and one comes or goes, in seconds
/// (owner: 1 to 2 times a minute, and every couple of minutes).
pub(super) const MOVE_EVERY: (u64, u64) = (30, 60);
pub(super) const COMING_EVERY: (u64, u64) = (60, 120);
/// How long one who went upstairs stays there, in seconds.
pub(super) const UPSTAIRS_FOR: (u64, u64) = (180, 360);
/// One in this many leaving goes upstairs instead.
const UPSTAIRS_ONE_IN: u64 = 4;
const UPSTAIRS: i64 = 7;
const LEAVER: i64 = 8;
const SEAT: i64 = 9;

/// Someone coming or going this tick.
pub(super) enum Coming {
    /// A new patron at the entrance, and the seat they are going to.
    In(Box<Mob>, usize),
    Out,
}

impl Folk {
    /// Whether one comes or goes now, and if one comes, them: one comes while
    /// there are no more than the target (those upstairs counted), if the
    /// entrance is clear and there is a seat for them.
    pub(super) fn coming(
        &mut self,
        world: &ServerWorld,
        place: (SiteId, u32),
        standing: &[(i64, i64)],
        tick: u64,
    ) -> Option<Coming> {
        if self.next_coming > tick {
            return None;
        }
        self.next_coming = self.after(COMING, tick, COMING_EVERY);
        let population = world.populations.0.get(&place)?;
        let mobs = &population.mobs;
        let patrons = (mobs.iter())
            .filter(|mob| mob.inn.is_some_and(InnRole::is_patron))
            .count();
        if patrons + self.upstairs.len() > self.target {
            return Some(Coming::Out);
        }
        let clear = !standing.contains(&ENTRANCE) && mobs.iter().all(|m| m.position != ENTRANCE);
        if !clear {
            return None;
        }
        let free = self.free_seats(mobs, standing);
        let patron = make_patron(world, self, ENTRANCE);
        let seat = self.pick_seat(&free, (SEAT, tick), None, patron.kind)?;
        Some(Coming::In(Box::new(patron), seat))
    }

    /// Lets someone come in (opening the entrance door for them) or sends
    /// one seated out, or upstairs.
    pub(super) fn come_or_go(
        &mut self,
        (population, place): (&mut Population, (SiteId, u32)),
        coming: Coming,
        tick: u64,
        opened: &mut Vec<Opened>,
    ) {
        match coming {
            Coming::In(mut patron, seat) => {
                let (x, y) = ENTRANCE;
                let runs = population.level().opening_runs_east_west(x, y);
                let inwards = Side::of(runs, ENTRANCE, (x, y + 1)).opposite();
                opened.extend(population.swing_door(place, ENTRANCE, Swing::Open(inwards)));
                patron.inn = Some(InnRole::to_seat(seat));
                patron.walk_to(self.seats[seat].at, tick);
                population.add_mob(*patron, tick);
            }
            Coming::Out => {
                let seated = Self::seated(&population.mobs);
                if seated.is_empty() {
                    return;
                }
                let index = seated[(self.roll(LEAVER, tick) % seated.len() as u64) as usize];
                if let Some(seat) = population.mobs[index].inn.and_then(InnRole::seat) {
                    self.leave_mess(population, seat, tick);
                }
                let up = self.roll(UPSTAIRS, tick).is_multiple_of(UPSTAIRS_ONE_IN);
                let (aim, to) = if up {
                    (Aim::Upstairs, STAIRS)
                } else {
                    (Aim::Out, ENTRANCE)
                };
                send(population, index, aim, to, tick);
            }
        }
    }

    /// Now and then one seated patron moves to a free seat at another table.
    pub(super) fn move_one(
        &mut self,
        population: &mut Population,
        standing: &[(i64, i64)],
        tick: u64,
    ) {
        if self.next_move > tick {
            return;
        }
        self.next_move = self.after(MOVE, tick, MOVE_EVERY);
        let seated = Self::seated(&population.mobs);
        if seated.is_empty() {
            return;
        }
        let index = seated[(self.roll(MOVE, tick) % seated.len() as u64) as usize];
        let from = population.mobs[index].inn.and_then(InnRole::seat);
        let table = from.map(|seat| self.seats[seat].table);
        let free = self.free_seats(&population.mobs, standing);
        let kind = population.mobs[index].kind;
        if let Some(seat) = self.pick_seat(&free, (SEAT, tick), table, kind) {
            if let Some(from) = from {
                self.leave_mess(population, from, tick);
            }
            send(
                population,
                index,
                Aim::Seat(seat),
                self.seats[seat].at,
                tick,
            );
        }
    }

    /// Those upstairs whose time is up come back down the stairs, if they
    /// are clear, to a free seat.
    pub(super) fn come_back(
        &mut self,
        population: &mut Population,
        standing: &[(i64, i64)],
        tick: u64,
    ) {
        let Some(at) = self.upstairs.iter().position(|(back, _)| *back <= tick) else {
            return;
        };
        let mobs = &population.mobs;
        let clear = !standing.contains(&STAIRS) && mobs.iter().all(|m| m.position != STAIRS);
        let free = self.free_seats(mobs, standing);
        let kind = self.upstairs[at].1.kind;
        let Some(seat) = (self.pick_seat(&free, (SEAT, tick), None, kind)).filter(|_| clear) else {
            return;
        };
        let (_, mut patron) = self.upstairs.remove(at);
        patron.put(STAIRS);
        patron.inn = Some(InnRole::to_seat(seat));
        patron.walk_to(self.seats[seat].at, tick);
        population.add_mob(patron, tick);
    }

    /// Takes a patron who has gone up the stairs off the level for a while.
    pub(super) fn gone_up(&mut self, population: &mut Population, id: Id, tick: u64) {
        if let Some(patron) = population.take_mob(id) {
            let back = self.after(UPSTAIRS, tick, UPSTAIRS_FOR);
            self.upstairs.push((back, patron));
        }
    }
}

/// Sends patron `index` towards `to`, about `aim`.
pub(super) fn send(population: &mut Population, index: usize, aim: Aim, to: (i64, i64), tick: u64) {
    let mob = &mut population.mobs[index];
    mob.inn = Some(InnRole::Patron { aim, seated: false });
    mob.walk_to(to, tick);
    let id = mob.id;
    population.wake(id, tick);
}
