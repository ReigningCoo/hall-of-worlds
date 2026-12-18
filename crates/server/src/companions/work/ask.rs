//! A hireling asked to work, or to stop (`CompanionAsk::Work`, `StopWork`):
//! checked to be its owner's hireling, up and somewhere it can work (on its
//! owner's level, or kept or waiting at The Way Inn), with what it works at
//! beside a free cell to stand in.

use shared::companion::{CompanionRefusal, Task, Work, WorkStop};
use shared::id::Id;

use super::Job;
use super::run::{Place, stop, where_works};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::companion::work_stand;

/// Most repeats of one piece of work, as a player's (`cooking::MOST_REPEATS`).
const MOST_RUNS: u32 = shared::cooking::MOST_REPEATS;

/// Sets `who` to `work`, or why not.
pub(crate) fn ask_work(
    client: &mut Client,
    world: &mut ServerWorld,
    who: Id,
    work: Work,
) -> Result<Id, CompanionRefusal> {
    let i = (client.companions.kept.iter())
        .position(|kept| kept.save.companion.id == who)
        .ok_or(CompanionRefusal::NotYours)?;
    if !client.companions.kept[i].save.companion.kind.is_hireling() {
        return Err(CompanionRefusal::NotHireling);
    }
    let place = where_works(client, world, who).ok_or(CompanionRefusal::CantWorkThere)?;
    let mut work = work;
    let spot = match (place, work.at) {
        (Place::Here(level), Some(at)) => {
            let visit = client
                .visit
                .as_ref()
                .ok_or(CompanionRefusal::CantWorkThere)?;
            let from = world.escortee_at(who).map(|(_, spot)| spot.cell());
            let spot = work_stand(visit.cells(), at, from.unwrap_or(at));
            Some((level, spot.ok_or(CompanionRefusal::CantWorkThere)?))
        }
        (Place::Here(_), None) => None,
        // Away it works where it is, at no bench.
        (Place::Away, _) => {
            work.at = None;
            None
        }
    };
    let runs = match &mut work.task {
        Task::Cook { count, .. } => {
            *count = (*count).clamp(1, MOST_RUNS);
            *count
        }
        Task::Repair { .. } => 1,
    };
    if let Some((level, spot)) = spot {
        world.send_to_work(level, who, Some(spot));
    }
    client.companions.kept[i].work = Some(Job {
        work,
        runs_left: runs,
        lands: None,
        since: world.action_clock.ticks(),
        told: None,
    });
    Ok(who)
}

/// `CompanionAsk::StopWork`: called off, if it was working.
pub(crate) fn stop_work(
    client: &mut Client,
    world: &mut ServerWorld,
    who: Id,
) -> Result<Id, CompanionRefusal> {
    let i = (client.companions.kept.iter())
        .position(|kept| kept.save.companion.id == who)
        .ok_or(CompanionRefusal::NotYours)?;
    if client.companions.kept[i].work.is_some() {
        stop(client, world, i, WorkStop::Asked);
    }
    Ok(who)
}
