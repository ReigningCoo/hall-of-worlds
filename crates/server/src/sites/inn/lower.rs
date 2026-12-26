//! The inn's lower floor (`shared::inn::LOWER`), down the stairs in the
//! kitchen's corner: a copy of it (`SiteId::InnLower`) for each group with
//! someone down there, and for each player in none. Only members of one group
//! ever share one. As the instances are, copies are kept by the home world,
//! never saved, and closed with all that was left in them once nobody is
//! there (`close_empty_inns`).
//!
//! Someone down there keeps their place in the instance above
//! (`InnState::above`) and goes back up into it. Leaving a group, or being
//! removed from it, puts them there, at the top of the stairs; joining one
//! puts them where they stand in its copy (`keep_groups_apart`).

use bevy::prelude::*;
use shared::inn::{self, spots};
use shared::site::Exit;
use shared::spot::Spot;
use std::collections::{BTreeMap, BTreeSet};

use super::moving::{carry_knowledge, come_in, instance_for, instance_of};
use super::{InnMove, inn_poi, move_inn};
use crate::ServerWorlds;
use crate::connections::Client;
use crate::sites::{Arrival, enter_site, leave};
use crate::storage::SiteId;

/// Stairs taken in the inn, if they are the ones to the lower floor or back:
/// done by `move_inn`, which can see who else is there.
pub(in crate::sites) fn take_lower_stairs(client: &mut Client, exit: Exit) -> bool {
    let from = client.visit.as_ref().map(|visit| visit.index);
    let going = match exit {
        Exit::Level(inn::LOWER) => InnMove::Down,
        Exit::Level(_) if from == Some(inn::LOWER) => InnMove::Up,
        _ => return false,
    };
    client.inn.moving = Some(going);
    true
}

/// Client `i` down the stairs. `false` if they have gone, as for the rest.
pub(super) fn go_down(clients: &mut [Client], i: usize, worlds: &mut ServerWorlds) -> bool {
    let copy = copy_for(clients, i);
    go_to_copy(
        &mut clients[i],
        worlds,
        copy,
        Spot::middle_of(spots::STAIR_DOWN),
    )
}

/// Client `i` into the inn onto the lower floor at `at`, where they were
/// saved (or a developer asked to be), with a place in an instance above.
pub(super) fn come_back(
    clients: &mut [Client],
    i: usize,
    worlds: &mut ServerWorlds,
    at: Spot,
) -> bool {
    let instance = instance_for(clients, i);
    let copy = match copy_of(&clients[i]) {
        Some(number) => (number, false),
        None => copy_for(clients, i),
    };
    let client = &mut clients[i];
    come_in(client, worlds, instance);
    client.inn.above = Some(instance.0);
    go_to_copy(client, worlds, copy, at)
}

/// Client `i` back up the stairs, into the instance they came down from.
pub(super) fn go_up(clients: &mut [Client], i: usize, worlds: &mut ServerWorlds) -> bool {
    let instance = instance_for(clients, i);
    let client = &mut clients[i];
    come_in(client, worlds, instance);
    client.inn.above = None;
    let id = SiteId::InnInstance(instance.0);
    carry_knowledge(&mut client.character, id, Some(id));
    let arrival = Arrival::At(Spot::middle_of(spots::STAIR_DOWN));
    let poi = inn_poi(client);
    enter_site(
        client,
        worlds.home_mut(),
        poi,
        id,
        inn::GROUND,
        arrival,
        false,
    )
}

/// Into copy `number` of the lower floor at `at`. A `fresh` one starts as
/// made.
fn go_to_copy(
    client: &mut Client,
    worlds: &mut ServerWorlds,
    (number, fresh): (u32, bool),
    at: Spot,
) -> bool {
    let above = instance_of(client).or(client.inn.above);
    leave(client, worlds.of(client.world));
    client.visit = None;
    client.inn.above = above;
    let id = SiteId::InnLower(number);
    let world = worlds.home_mut();
    if fresh {
        world.close_inn(id);
    }
    carry_knowledge(&mut client.character, id, above.map(SiteId::InnInstance));
    let poi = inn_poi(client);
    enter_site(client, world, poi, id, inn::LOWER, Arrival::At(at), false)
}

/// The copy of the lower floor someone is on, if any.
fn copy_of(client: &Client) -> Option<u32> {
    match client.visit.as_ref()?.id {
        SiteId::InnLower(number) => Some(number),
        _ => None,
    }
}

/// The copy client `i` goes down into, and whether it is new: the one with
/// their group mates (the most of them), else one of their own, numbered the
/// lowest not in use.
fn copy_for(clients: &[Client], i: usize) -> (u32, bool) {
    let mut used = BTreeSet::new();
    let mut mates: BTreeMap<u32, usize> = BTreeMap::new();
    for (j, other) in clients.iter().enumerate() {
        if j != i
            && !other.is_gone()
            && let Some(number) = copy_of(other)
        {
            used.insert(number);
            if clients[i].in_group_with(other.entity_id()) {
                *mates.entry(number).or_default() += 1;
            }
        }
    }
    let most = (mates.iter()).max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)));
    match most {
        Some((&number, _)) => (number, false),
        None => {
            let free = (1..).find(|number| !used.contains(number));
            (free.unwrap_or(1), true)
        }
    }
}

/// Every tick, once groups are as they now are: whoever has left one goes
/// up, nobody stays with someone who isn't of their group, and members on
/// different copies come together on one.
pub(crate) fn keep_groups_apart(clients: &mut [Client], worlds: &mut ServerWorlds) {
    for i in 0..clients.len() {
        let left = clients[i].take_left_group();
        let Some(number) = copy_of(&clients[i]).filter(|_| !clients[i].is_gone()) else {
            continue;
        };
        let stays = if left || with_a_stranger(clients, i, number) {
            clients[i].inn.moving = Some(InnMove::Up);
            move_inn(clients, i, worlds)
        } else {
            join_mates(clients, i, number, worlds)
        };
        if !stays {
            let world = clients[i].world;
            clients[i].disconnect(worlds.of(world));
        }
    }
}

/// Whether anyone before client `i` in the list is on their copy, `number`,
/// without being of their group.
fn with_a_stranger(clients: &[Client], i: usize, number: u32) -> bool {
    (clients[..i].iter()).any(|other| {
        !other.is_gone()
            && copy_of(other) == Some(number)
            && !clients[i].in_group_with(other.entity_id())
    })
}

/// Puts client `i`, on copy `number`, where they stand on the copy with the
/// most of their group, the lowest number of those with as many. Whoever
/// leaves a copy last takes along what lies on its floor.
fn join_mates(clients: &mut [Client], i: usize, number: u32, worlds: &mut ServerWorlds) -> bool {
    let mut on: BTreeMap<u32, usize> = BTreeMap::from([(number, 1)]);
    for other in clients.iter().filter(|other| !other.is_gone()) {
        if clients[i].in_group_with(other.entity_id())
            && let Some(theirs) = copy_of(other)
        {
            *on.entry(theirs).or_default() += 1;
        }
    }
    let most = (on.iter()).max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)));
    let to = most.map_or(number, |(&to, _)| to);
    if to == number {
        return true;
    }
    if on[&number] == 1 {
        carry_things(worlds, SiteId::InnLower(number), SiteId::InnLower(to));
    }
    let client = &mut clients[i];
    info!("{} joins their group below the inn", client.in_log());
    let Some(at) = client.visit.as_ref().map(|visit| visit.spot()) else {
        return true;
    };
    go_to_copy(client, worlds, (to, false), at)
}

/// Everything lying on the lower floor's copy `from` onto `to`, where it lay.
fn carry_things(worlds: &mut ServerWorlds, from: SiteId, to: SiteId) {
    let world = worlds.home_mut();
    let left = (world.site_mut(from).levels.get_mut(&inn::LOWER))
        .map(|level| std::mem::take(&mut level.ground));
    let ground = &mut (world.site_mut(to).levels.entry(inn::LOWER).or_default()).ground;
    for (spot, items) in left.unwrap_or_default().0 {
        ground.entry(spot).or_default().extend(items);
    }
}

#[cfg(test)]
mod tests;
