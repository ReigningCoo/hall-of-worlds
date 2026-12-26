//! Into and out of The Way Inn's instances. There is one inn for every world:
//! its instances (`SiteId::InnInstance`) are kept by the home world, so while
//! someone is in one their client counts as in the home world
//! (`Client::world`), and `InnState::from` keeps the world they came into
//! the Hall from, where they are saved and go back to.

use shared::door::Swing;
use shared::inn::{self, spots};
use shared::protocol::ServerMessage;
use shared::site::Exit;
use shared::spot::Spot;
use std::collections::{BTreeMap, BTreeSet};

use super::{InnMove, inn_poi};
use crate::connections::Client;
use crate::sites::doors::{DoorKey, keep_door};
use crate::sites::{Arrival, enter_site, leave, resume};
use crate::storage::{CharacterWorldSave, SiteId, VisitSave};
use crate::{ServerWorld, ServerWorlds, hall as server_hall};

/// The most players in one instance of the inn (owner).
pub(crate) const MOST_IN_ONE: usize = 30;

/// Where in the inn someone goes in to.
#[derive(Clone, Copy, Debug)]
enum Into {
    /// Inside its entrance, from the Hall.
    Entrance,
    /// Onto this floor and spot.
    Place(u32, Spot),
    /// Beside their own bed, waking.
    Bed,
}

/// Does client `i`'s `InnState::moving`, if it asked for one. `false` if the
/// client has gone.
pub(crate) fn move_inn(clients: &mut [Client], i: usize, worlds: &mut ServerWorlds) -> bool {
    let Some(going) = clients[i].inn.moving.take() else {
        return true;
    };
    match going {
        InnMove::In { at } => {
            let to = match at {
                None => Into::Entrance,
                Some((inn::LOWER, spot)) if !in_a_fire(inn::LOWER, spot) => {
                    return super::lower::come_back(clients, i, worlds, spot);
                }
                // The inn's fires are always lit: nobody comes to in one.
                Some((level, spot)) if in_a_fire(level, spot) => Into::Bed,
                Some((level, spot)) => Into::Place(level, spot),
            };
            let instance = instance_for(clients, i);
            go_in(&mut clients[i], worlds, instance, to)
                && super::folk::greet_in_room(&mut clients[i], worlds.home_mut())
        }
        InnMove::Wake => {
            let instance = instance_for(clients, i);
            go_in(&mut clients[i], worlds, instance, Into::Bed)
                && super::folk::greet_in_room(&mut clients[i], worlds.home_mut())
        }
        InnMove::Down => super::lower::go_down(clients, i, worlds),
        InnMove::Up => super::lower::go_up(clients, i, worlds),
        InnMove::Out => out_of_inn(&mut clients[i], worlds),
    }
}

/// Whether `spot` on the inn's floor `index` is in a fireplace's or hearth's
/// fire.
fn in_a_fire(index: u32, spot: Spot) -> bool {
    let (x, y) = spot.cell();
    inn::level(index).is_some_and(|floor| floor.level.has_fireplace_at(x, y))
}

/// Everyone killed since their messages were read, by a mob or a shot, wakes in
/// their bed this same tick, before anyone is told or saved anything.
pub(crate) fn wake_killed(clients: &mut [Client], worlds: &mut ServerWorlds) {
    for i in 0..clients.len() {
        let killed = matches!(clients[i].inn.moving, Some(InnMove::Wake));
        if killed && !clients[i].is_gone() && !move_inn(clients, i, worlds) {
            let world = clients[i].world;
            clients[i].disconnect(worlds.of(world));
        }
    }
}

/// The instance someone is in, if any: on the lower floor, the one they went
/// down from.
pub(super) fn instance_of(client: &Client) -> Option<u32> {
    match client.visit.as_ref()?.id {
        SiteId::InnInstance(number) => Some(number),
        SiteId::InnLower(_) => client.inn.above,
        _ => None,
    }
}

/// The instance client `i` goes into: the one they are in already, else
/// one a group mate is in with room (the fullest of those), else `choose`'s
/// from how many everyone else's has; and whether it is new.
pub(super) fn instance_for(clients: &[Client], i: usize) -> (u32, bool) {
    if let Some(number) = instance_of(&clients[i]) {
        return (number, false);
    }
    let mut counts: BTreeMap<u32, usize> = BTreeMap::new();
    let mut with_mates: BTreeSet<u32> = BTreeSet::new();
    for (j, other) in clients.iter().enumerate() {
        if j != i
            && !other.is_gone()
            && let Some(number) = instance_of(other)
        {
            *counts.entry(number).or_default() += 1;
            if clients[i].in_group_with(other.entity_id()) {
                with_mates.insert(number);
            }
        }
    }
    let mates: BTreeMap<u32, usize> = (counts.iter())
        .filter(|&(number, &count)| with_mates.contains(number) && count < MOST_IN_ONE)
        .map(|(&number, &count)| (number, count))
        .collect();
    let number = if mates.is_empty() {
        choose(&counts)
    } else {
        choose(&mates)
    };
    (number, !counts.contains_key(&number))
}

/// Of the instances in use, by how many are in each: the fullest with room
/// (the lowest number of those as full), else a new one numbered the lowest
/// not in use.
pub(super) fn choose(counts: &BTreeMap<u32, usize>) -> u32 {
    let with_room = counts.iter().filter(|&(_, &count)| count < MOST_IN_ONE);
    let fullest = with_room.max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)));
    match fullest {
        Some((&number, _)) => number,
        None => (1..)
            .find(|number| !counts.contains_key(number))
            .unwrap_or(1),
    }
}

/// Off the level the client is on, into the home world, which keeps the inn,
/// with their own rooms open there. A `fresh` instance `number` starts as
/// made, whatever one of that number left.
pub(super) fn come_in(
    client: &mut Client,
    worlds: &mut ServerWorlds,
    (number, fresh): (u32, bool),
) {
    leave(client, worlds.of(client.world));
    client.visit = None;
    client.unsaved = true;
    client.inn.from = client.inn.from.or(client.world);
    client.world = Some(worlds.home_id());
    let world = worlds.home_mut();
    if fresh {
        world.close_inn(SiteId::InnInstance(number));
    }
    super::own_room::open_own_room(client, world);
}

/// Into instance `number` of the inn (`come_in`): inside its entrance, or
/// elsewhere in it (`to`).
fn go_in(
    client: &mut Client,
    worlds: &mut ServerWorlds,
    (number, fresh): (u32, bool),
    to: Into,
) -> bool {
    let id = SiteId::InnInstance(number);
    come_in(client, worlds, (number, fresh));
    client.inn.above = None;
    let world = worlds.home_mut();
    carry_knowledge(&mut client.character, id, None);
    let poi = inn_poi(client);
    match to {
        Into::Place(level, position) => {
            let save = VisitSave {
                site: id,
                level,
                position,
                from_wilderness: false,
            };
            resume(client, world, save)
        }
        Into::Bed => {
            // Their things as kept now, gathered from an old save if need be.
            let own = (client.character_id).and_then(|id| world.own_room(SiteId::InnRoom(id)));
            let spot = super::waking::waking_spot(client, own.unwrap_or(&client.inn.room));
            let arrival = Arrival::At(spot);
            enter_site(client, world, poi, id, inn::UPSTAIRS, arrival, false)
        }
        Into::Entrance => {
            // In from the Hall by a way in (not back to a save's place).
            crate::quests::tutorial::deed(client, shared::tutorial::Deed::BackIn);
            close_entrance(world, id);
            let arrival = Arrival::From(Exit::WorldMap);
            enter_site(client, world, poi, id, inn::GROUND, arrival, false)
        }
    }
}

/// What they remember of the inn's layout goes with them into another
/// instance; what they remember of its doors and bags doesn't, but for those
/// of `same`: the instance they are still in, going to its lower floor or back.
pub(super) fn carry_knowledge(
    character: &mut CharacterWorldSave,
    id: SiteId,
    same: Option<SiteId>,
) {
    let others: Vec<SiteId> = (character.memory.keys().copied())
        .filter(|other| other.is_inn() && *other != id)
        .collect();
    for other in others {
        if let Some(memory) = character.memory.remove(&other) {
            character.memory.entry(id).or_insert(memory);
        }
        character.site_versions.remove(&other);
        character.left_at.remove(&other);
    }
    let kept = |other: &SiteId| !other.is_inn() || Some(*other) == same;
    character.bags.retain(|other, _| kept(other));
    character.doors.retain(|other, _| kept(other));
}

/// The entrance door shut behind whoever comes in, so walking on doesn't take
/// them straight back out. Nobody stands in it: stepping onto it leaves.
fn close_entrance(world: &mut ServerWorld, id: SiteId) {
    if world.open_site(id).is_err() {
        return;
    }
    let ground = world.site(id).levels.get(&inn::GROUND);
    let door = ground.and_then(|level| level.doors.get(&spots::ENTRANCE).copied());
    if let Some(mut door) = door.filter(|door| door.swing != Swing::Closed) {
        door.swing = Swing::Closed;
        let at = spots::ENTRANCE;
        let key = DoorKey {
            site: id,
            index: inn::GROUND,
            at,
        };
        keep_door(world, key, door);
    }
}

/// Out of the inn into the Hall opposite the gate their Astrolabe is set to
/// (owner), dark or not, in the world they came from.
pub(crate) fn out_of_inn(client: &mut Client, worlds: &mut ServerWorlds) -> bool {
    leave(client, worlds.of(client.world));
    super::close_own_room(client, worlds.home_mut());
    let now = worlds.action_clock().ticks();
    if !super::take_back::take_back(client, now) {
        return false;
    }
    client.visit = None;
    client.inn.above = None;
    if let Some(from) = client.inn.from.take() {
        client.world = Some(from);
    }
    let world = worlds.of(client.world);
    let out = client.inn_exit();
    client.unsaved = true;
    crate::quests::tutorial::deed(client, shared::tutorial::Deed::ReachedHall);
    // The home world's clock may not be theirs.
    client.link.send(&ServerMessage::WorldClock(world.time()))
        && server_hall::enter(client, world, out)
}

/// Closes the instances, and the copies of the lower floor, nobody is in any
/// more: what was left in them goes.
pub(crate) fn close_empty_inns(clients: &[Client], worlds: &mut ServerWorlds) {
    let in_use: BTreeSet<u32> = (clients.iter())
        .filter(|client| !client.is_gone())
        .filter_map(instance_of)
        .collect();
    let world = worlds.home_mut();
    for number in world.open_inns() {
        if !in_use.contains(&number) {
            world.close_inn(SiteId::InnInstance(number));
        }
    }
    let here = |id| {
        let visit = |client: &Client| client.visit.as_ref().map(|visit| visit.id);
        (clients.iter()).any(|client| !client.is_gone() && visit(client) == Some(id))
    };
    for id in world.open_lowers() {
        if !here(id) {
            world.close_inn(id);
        }
    }
}

#[cfg(test)]
mod tests;
