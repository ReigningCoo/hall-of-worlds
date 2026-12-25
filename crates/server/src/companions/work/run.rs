//! Each tick, a client's hirelings' work moved on: where each works
//! (`where_works`), getting there (giving up after `GIVE_UP_SECONDS`), each
//! run begun once checked (its time, acted out for those who see it) and
//! done when it lands, its owner told, until every run is done or it can't
//! go on.

use shared::companion::{CompanionNews, WorkStop, Worked, Working};
use shared::id::Id;
use shared::protocol::{Busy, ServerMessage};

use crate::connections::Client;
use crate::entities::Mob;
use crate::storage::SiteId;
use crate::{ServerWorld, TICKS_PER_SECOND};

/// Ticks a second.
const PER_SECOND: u64 = TICKS_PER_SECOND as u64;

/// How long a hireling tries to get to its work (Claude's first guess).
const GIVE_UP_SECONDS: u64 = 30;

/// Where a hireling works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// On its owner's level, at this place.
    Here((SiteId, u32)),
    /// Kept or waiting at The Way Inn, away from its owner: where it is.
    Away,
}

/// Where companion `who` can work now, if anywhere.
pub(super) fn where_works(client: &Client, world: &ServerWorld, who: Id) -> Option<Place> {
    let kept = (client.companions.kept.iter()).find(|kept| kept.save.companion.id == who)?;
    if kept.save.out {
        return None;
    }
    let owners = client.visit.as_ref().map(|visit| visit.population());
    match world.escortee_at(who) {
        Some((place, _)) if Some(place) == owners => Some(Place::Here(place)),
        _ if kept.save.at_inn || kept.save.waiting => Some(Place::Away),
        _ => None,
    }
}

/// A run worked out before it begins: how long it takes, or `None` if it
/// can't be done now.
pub(super) struct Begun {
    pub(super) ticks: u64,
}

/// Moves on every one of `client`'s hirelings' work.
pub(crate) fn work_for_owner(client: &mut Client, world: &mut ServerWorld, tick: u64) {
    for i in 0..client.companions.kept.len() {
        if client.companions.kept[i].work.is_some() {
            work_on(client, world, i, tick);
        }
    }
}

fn work_on(client: &mut Client, world: &mut ServerWorld, i: usize, tick: u64) {
    let who = client.companions.kept[i].save.companion.id;
    let Some(place) = where_works(client, world, who) else {
        return stop(client, world, i, WorkStop::Gone);
    };
    let Some(job) = client.companions.kept[i].work.clone() else {
        return;
    };
    let ability = job.work.task.ability();
    if let Place::Here(level) = place
        && let Some((_, _, false)) = world.at_work(level, who)
    {
        if tick.saturating_sub(job.since) > GIVE_UP_SECONDS * PER_SECOND {
            return stop(client, world, i, WorkStop::CantGetThere);
        }
        return tell(client, i, Working::Going(ability));
    }
    match job.lands {
        None => {
            let Some(begun) = begin(client, world, i, place) else {
                return stop(client, world, i, WorkStop::RanOut);
            };
            if let Place::Here(_) = place {
                let ticks = begun.ticks.min(u64::from(u32::MAX)) as u32;
                world.busy.push((who, Busy::Work(ability), ticks));
            }
            let seconds = begun.ticks.div_ceil(PER_SECOND) as u32;
            if let Some(job) = client.companions.kept[i].work.as_mut() {
                job.lands = Some(tick + begun.ticks);
            }
            let left = job.runs_left - 1;
            tell(
                client,
                i,
                Working::At {
                    ability,
                    seconds,
                    left,
                },
            );
        }
        Some(lands) if tick >= lands => land(client, world, i, place, tick),
        Some(_) => {}
    }
}

/// Works out the next run, as each craft does.
fn begin(client: &mut Client, world: &mut ServerWorld, i: usize, place: Place) -> Option<Begun> {
    let job = client.companions.kept[i].work.as_ref()?;
    match &job.work.task {
        shared::companion::Task::Cook { .. } => super::cook::begin(client, world, i, place),
        shared::companion::Task::Repair { item } => {
            super::repair::begin(client, world, i, place, *item)
        }
        _ => super::crafts::begin(client, world, i, place),
    }
}

/// A run landed: done by its craft's rules, its owner told, the next begun
/// later, or all done.
fn land(client: &mut Client, world: &mut ServerWorld, i: usize, place: Place, tick: u64) {
    let Some(job) = client.companions.kept[i].work.clone() else {
        return;
    };
    let worked = match &job.work.task {
        shared::companion::Task::Cook { .. } => super::cook::land(client, world, i, place, tick),
        shared::companion::Task::Repair { item } => {
            super::repair::land(client, world, i, place, (*item, tick))
        }
        _ => super::crafts::land(client, world, i, place, tick),
    };
    let Some(worked) = worked else {
        return stop(client, world, i, WorkStop::RanOut);
    };
    let who = client.companions.kept[i].save.companion.id;
    let _ = send(client, CompanionNews::Worked { who, worked });
    let _ = client.send_inventory();
    let _ = super::super::sheet::tell_sheets(client, world);
    let left = job.runs_left - 1;
    if left == 0 {
        let ability = job.work.task.ability();
        let _ = send(
            client,
            CompanionNews::Worked {
                who,
                worked: Worked::Done(ability),
            },
        );
        return end(client, world, i);
    }
    if let Some(job) = client.companions.kept[i].work.as_mut() {
        job.runs_left = left;
        job.lands = None;
    }
}

/// Stops hireling `i`'s work, telling its owner why.
pub(super) fn stop(client: &mut Client, world: &mut ServerWorld, i: usize, why: WorkStop) {
    let who = client.companions.kept[i].save.companion.id;
    let _ = send(
        client,
        CompanionNews::Worked {
            who,
            worked: Worked::Stopped(why),
        },
    );
    end(client, world, i);
}

/// Its work forgotten, and it back to following.
fn end(client: &mut Client, world: &mut ServerWorld, i: usize) {
    let who = client.companions.kept[i].save.companion.id;
    client.companions.kept[i].work = None;
    // Held off any level (its owner on the world map), it forgets it too.
    if let Some(tie) = (client.companions.kept[i].held.as_mut()).and_then(Mob::companion_mut) {
        tie.work = None;
    }
    if let Some((place, _)) = world.escortee_at(who) {
        world.send_to_work(place, who, None);
    }
    let _ = send(client, CompanionNews::Work { who, doing: None });
}

/// Tells its owner what it is doing, when it changed.
fn tell(client: &mut Client, i: usize, doing: Working) {
    let who = client.companions.kept[i].save.companion.id;
    let Some(job) = client.companions.kept[i].work.as_mut() else {
        return;
    };
    if job.told == Some(doing) {
        return;
    }
    job.told = Some(doing);
    let doing = Some(doing);
    let _ = send(client, CompanionNews::Work { who, doing });
}

fn send(client: &mut Client, news: CompanionNews) -> bool {
    client.link.send(&ServerMessage::Companion(news))
}
