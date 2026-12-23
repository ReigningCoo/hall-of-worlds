//! The instance's own Garrick (`garrick.rs`) on the ground floor: he wanders
//! between the tables, the bar's end and the archway, and now and then walks
//! up to one of the staff, who stops and faces him while they talk, or to a
//! patron at their table, who turns to him (owner, 2026-11-30).

use shared::id::Id;
use shared::inn::spots::START;

use super::{Folk, InnRole, SECOND};
use crate::entities::{Doing, Population};

/// How long, in seconds: talking with someone, and looking round a place.
const TALKING: (u64, u64) = (8, 16);
const LOOKING: (u64, u64) = (5, 12);
/// Times he sets off without getting there before giving up on it.
const GIVE_UP_AFTER: u8 = 4;
/// Seconds walking before he counts as held up: longer than the staff, as he
/// strolls (`Mob::stroll`).
const STUCK_AFTER: u64 = 24;
const CHOOSE: i64 = 70;
const STAY: i64 = 71;

/// The instance's innkeeper and what he is about.
#[derive(Debug)]
pub(super) struct Keeper {
    pub(super) id: Id,
    /// Who or where he is going to.
    going: Option<Visit>,
    /// There until then.
    until: Option<u64>,
    tries: u8,
}

/// Someone to talk to (staff or a patron), or a place to look round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visit {
    Someone(Id),
    Place((i64, i64)),
}

impl Keeper {
    pub(super) fn new(id: Id) -> Self {
        Self {
            id,
            going: None,
            until: None,
            tries: 0,
        }
    }
}

impl Folk {
    /// Minds the innkeeper: on to his next visit once done with the last.
    pub(super) fn keep(&mut self, population: &mut Population, tick: u64) {
        let Some(mut keeper) = self.keeper.take() else {
            return;
        };
        self.mind_keeper(&mut keeper, population, tick);
        self.keeper = Some(keeper);
    }

    fn mind_keeper(&mut self, keeper: &mut Keeper, population: &mut Population, tick: u64) {
        let Some(index) = population.mobs.iter().position(|mob| mob.id == keeper.id) else {
            return;
        };
        let target = |going: Option<Visit>, population: &Population| match going? {
            Visit::Someone(id) => (population.mobs.iter())
                .find(|mob| mob.id == id)
                .map(|mob| mob.position),
            Visit::Place(cell) => Some(cell),
        };
        let at = population.mobs[index].position;
        let beside = |cell: (i64, i64)| (cell.0 - at.0).abs().max((cell.1 - at.1).abs()) <= 1;
        match population.mobs[index].doing {
            Doing::Idle => {}
            Doing::GoingHome { since } if tick.saturating_sub(since) > STUCK_AFTER * SECOND => {
                population.mobs[index].doing = Doing::Idle;
            }
            // Walking: beside whoever he is going to, he stops to talk.
            _ => {
                let to = target(keeper.going, population);
                if matches!(keeper.going, Some(Visit::Someone(_))) && to.is_some_and(beside) {
                    population.mobs[index].doing = Doing::Idle;
                    self.meet(keeper, population, index, tick);
                }
                return;
            }
        }
        if let Some(until) = keeper.until {
            if until > tick {
                return;
            }
            keeper.until = None;
            keeper.going = None;
        }
        if keeper.going.is_none() {
            keeper.going = Some(self.choose_visit(population, tick));
            keeper.tries = 0;
        }
        let Some(to) = target(keeper.going, population) else {
            // Gone (out, or upstairs): somewhere else next.
            keeper.going = None;
            return;
        };
        let there = match keeper.going {
            Some(Visit::Someone(_)) => beside(to),
            _ => to == at,
        };
        if there || keeper.tries >= GIVE_UP_AFTER {
            self.meet(keeper, population, index, tick);
        } else {
            keeper.tries += 1;
            population.mobs[index].walk_to(to, tick);
            population.wake(keeper.id, tick);
        }
    }

    /// He has got there: facing whoever he came to, who stops (staff) and
    /// faces him, for a talk; or looking round a place for a while.
    fn meet(&mut self, keeper: &mut Keeper, population: &mut Population, index: usize, tick: u64) {
        let spot = population.mobs[index].spot;
        let (stay, other) = match keeper.going {
            Some(Visit::Someone(id)) => (TALKING, Some(id)),
            _ => (LOOKING, None),
        };
        let until = self.after(STAY, tick, stay);
        keeper.until = Some(until);
        keeper.tries = 0;
        let Some(other) = other else {
            return;
        };
        let Some(them) = population.mobs.iter_mut().find(|mob| mob.id == other) else {
            return;
        };
        let theirs = them.spot;
        them.face(spot);
        if matches!(them.inn, Some(InnRole::Staff(_))) {
            them.doing = Doing::Idle;
            if let Some(worker) = self.staff.iter_mut().find(|w| w.id == other) {
                worker.held = Some(until);
            }
        }
        population.mobs[index].face(theirs);
    }

    /// Where he goes next: one of the staff (half the time), a seated
    /// patron (a quarter), else a place to look round.
    fn choose_visit(&self, population: &Population, tick: u64) -> Visit {
        let roll = self.roll(CHOOSE, tick);
        let pick = |list: &[Id]| (!list.is_empty()).then(|| list[(roll / 4) as usize % list.len()]);
        let present = |id: &Id| population.mobs.iter().any(|mob| mob.id == *id);
        let someone = match roll % 4 {
            0 | 1 => {
                let staff: Vec<Id> = (self.staff.iter())
                    .filter(|worker| worker.held.is_none_or(|held| held <= tick))
                    .map(|worker| worker.id)
                    .filter(present)
                    .collect();
                pick(&staff)
            }
            2 => {
                let seated: Vec<Id> = (population.mobs.iter())
                    .filter(|mob| mob.inn.and_then(InnRole::seated_on).is_some())
                    .map(|mob| mob.id)
                    .collect();
                pick(&seated)
            }
            _ => None,
        };
        if let Some(id) = someone {
            return Visit::Someone(id);
        }
        let places: Vec<(i64, i64)> = (self.posts.corners.iter().flatten())
            .chain(&self.posts.bar_end)
            .map(|post| post.at)
            .chain([START])
            .collect();
        Visit::Place(places[(roll / 4) as usize % places.len()])
    }
}
