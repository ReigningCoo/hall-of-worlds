//! Abilities used at a cell from the menu of choices (FAB menu plan PR 3):
//! Search, Fell Tree, Collect Water, Feed, Make Campfire, Shoot here, a
//! spell cast at a spot, and Extinguish and Relight (sent as themselves). Each is done facing the cell from beside it, as by
//! hand: within a cell of it now, else walking to the seen cell beside it
//! nearest the player first; then the player turns to it and the ability is
//! queued as if pressed (`Manual`), a frame later, once the turn is in.

use bevy::prelude::*;
use shared::ability::BarThing;
use shared::facing::Heading;
use shared::protocol::ClientMessage;
use shared::spot::Spot;

use super::super::manual::Manual;
use crate::common::{CurrentDungeon, FaceTowards, MapPosition, Target};
use crate::connection::ToServer;
use crate::player::{Arrived, TakeStep, TravelTo, Walking};

/// What to do at a cell once beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::abilities) struct Job {
    pub(in crate::abilities) cell: (i64, i64),
    pub(in crate::abilities) thing: BarThing,
    /// The spot to shoot at, for Ranged Attack.
    pub(in crate::abilities) aimed: Option<Spot>,
    /// Done instead of using `thing`.
    pub(in crate::abilities) as_itself: Option<AsItself>,
}

/// What isn't an ability, asked for by a message of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::abilities) enum AsItself {
    /// Put out the fire there.
    Extinguish,
    /// Relight the dark gate there.
    Relight,
}

/// The job walked to, and the cell beside it walked to.
#[derive(Resource, Default)]
pub(in crate::abilities) struct GoingTo(Option<(Job, (i64, i64))>);

/// Whether `cell` is beside `at` (and not under it): where these are done from.
pub(in crate::abilities) fn beside(at: (i64, i64), cell: (i64, i64)) -> bool {
    at != cell && (cell.0 - at.0).abs().max((cell.1 - at.1).abs()) <= 1
}

/// The seen cell beside `cell` that can be walked on, nearest `from`.
fn beside_cell(dungeon: &CurrentDungeon, from: (i64, i64), cell: (i64, i64)) -> Option<(i64, i64)> {
    let level = &dungeon.level;
    let near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (cell.0 + dx, cell.1 + dy)));
    near.filter(|&near| near != cell)
        .filter(|&(x, y)| level.is_walkable(x, y) && dungeon.remembered.is_seen(x, y))
        .min_by_key(|&(x, y)| (x - from.0).pow(2) + (y - from.1).pow(2))
}

/// What doing it needs: the queue, the target, turning and the server.
pub(in crate::abilities) type Doing<'w> = (
    ResMut<'w, Manual>,
    ResMut<'w, Target>,
    MessageWriter<'w, FaceTowards>,
    MessageWriter<'w, ToServer>,
);

/// Turns from `at` to the job's cell and queues it.
pub(in crate::abilities) fn act(
    job: Job,
    at: (i64, i64),
    (manual, target, face, to_server): &mut Doing,
) {
    let (from, to) = (Spot::middle_of(at), Spot::middle_of(job.cell));
    if let Some(heading) = Heading::towards(from, to) {
        to_server.write(ToServer(ClientMessage::Face(heading)));
        face.write(FaceTowards(to));
    }
    if let Some(what) = job.as_itself {
        // After the turn, so the server finds the fire faced.
        to_server.write(ToServer(match what {
            AsItself::Extinguish => ClientMessage::Extinguish,
            AsItself::Relight => ClientMessage::Relight,
        }));
        return;
    }
    if job.aimed.is_some() {
        target.0 = None;
        manual.aimed = job.aimed;
    }
    manual.queued.retain(|&one| one != job.thing);
    manual.queued.push_front(job.thing);
    // Asked next frame, facing the cell.
    manual.settle = true;
}

/// Does `job`: now beside it, else once walked there.
pub(in crate::abilities) fn start(
    job: Job,
    (dungeon, player): (&CurrentDungeon, &MapPosition),
    walking: &mut GoingTo,
    travel: &mut MessageWriter<TravelTo>,
    doing: &mut Doing,
) {
    let at = (player.x, player.y);
    if beside(at, job.cell) {
        walking.0 = None;
        act(job, at, doing);
    } else if let Some((x, y)) = beside_cell(dungeon, at, job.cell) {
        walking.0 = Some((job, (x, y)));
        travel.write(TravelTo { x, y });
    }
}

/// Walking anywhere else, or a step of their own: not going to do it.
pub(in crate::abilities) fn change_of_mind(
    (mut steps, mut walking_msgs): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    mut walking: ResMut<GoingTo>,
) {
    let stepped = steps.read().count() + walking_msgs.read().count() > 0;
    let to = walking.0.map(|(_, to)| to);
    let elsewhere = (journeys.read()).any(|journey| Some((journey.x, journey.y)) != to);
    if stepped || elsewhere {
        walking.0 = None;
    }
}

/// Arriving beside the cell does it.
pub(in crate::abilities) fn act_on_arrival(
    mut arrivals: MessageReader<Arrived>,
    mut walking: ResMut<GoingTo>,
    mut doing: Doing,
) {
    let Some(&Arrived { x, y }) = arrivals.read().last() else {
        return;
    };
    if let Some((job, to)) = walking.0.take()
        && to == (x, y)
    {
        act(job, (x, y), &mut doing);
    }
}
