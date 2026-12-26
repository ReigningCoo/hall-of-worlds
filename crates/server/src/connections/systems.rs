//! The systems over every connection: saving, mobs, entities, the ground and the
//! time, each world with the players in it.

use bevy::prelude::*;
use shared::protocol::ServerMessage;
use shared::world::{MINUTES_PER_HOUR, WorldId};
use std::collections::BTreeSet;

use super::{Client, Connections, Phase};
use crate::ground::{self};
use crate::{ServerWorld, ServerWorlds};

/// Calls `each` with every open world and the clients in it (none for a world
/// nobody is in, which still has to settle its mobs). Clients are put in order
/// of their worlds for it, keeping their order within each.
pub(crate) fn for_each_world(
    clients: &mut [Client],
    worlds: &mut ServerWorlds,
    mut each: impl FnMut(&mut [Client], &mut ServerWorld),
) {
    clients.sort_by_key(|client| client.world);
    for (id, world) in worlds.iter_mut() {
        let start = clients.partition_point(|client| client.world < Some(id));
        let end = clients.partition_point(|client| client.world <= Some(id));
        each(&mut clients[start..end], world);
    }
}

/// Saves every character and site that has changed, then closes worlds nobody
/// has been in for a while.
pub(crate) fn save_changes(mut connections: ResMut<Connections>, mut worlds: ResMut<ServerWorlds>) {
    save_all(&mut connections, &mut worlds);
    // In the inn, the world they came from stays open for them too.
    let in_use: BTreeSet<WorldId> = (connections.clients.iter())
        .flat_map(|client| [client.world, client.inn.from])
        .flatten()
        .collect();
    worlds.close_idle(&in_use);
}

/// Whether `save_changes` is due: every `SAVE_EVERY` of real time; at once
/// after what changed more than one save (`ServerWorld::save_soon`: a player
/// left, a trade, a hire, a camp cleared), as a crash between them would copy
/// or lose things; and at once when the server has just been paused (a phone's player sending the
/// game to the background pauses it, and the phone may then stop it without
/// asking).
pub(crate) fn save_due(
    time: Res<Time<Real>>,
    worlds: Res<ServerWorlds>,
    mut last: Local<Option<std::time::Duration>>,
    mut was_paused: Local<bool>,
) -> bool {
    let now = time.elapsed();
    let paused = worlds.clock().is_paused();
    let just_paused = paused && !*was_paused;
    *was_paused = paused;
    let last = last.get_or_insert(now);
    let due = just_paused || worlds.save_soon() || now >= *last + crate::SAVE_EVERY;
    if due {
        *last = now;
    }
    due
}

/// Queues everything changed to be saved: mobs, characters and sites, in every
/// world, and the server's clocks.
pub(crate) fn save_all(connections: &mut Connections, worlds: &mut ServerWorlds) {
    for_each_world(&mut connections.clients, worlds, |clients, world| {
        world.save_mobs();
        for client in clients {
            client.save(world);
        }
        world.save_sites();
        world.save_soon = false;
    });
    worlds.save_server();
}

/// Every tick: mobs do what they are doing.
pub(crate) fn run_mobs(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
    options: Res<crate::ServerOptions>,
) {
    for_each_world(&mut connections.clients, &mut worlds, |clients, world| {
        crate::entities::keep_wild_areas(clients, world);
        crate::entities::run_mobs(clients, world);
        crate::sites::traps::run_traps(clients, world);
        crate::sites::burn_standing(clients, world);
    });
    // Killed on Ironman: deleted, and asked for a new character.
    let Connections {
        clients, accounts, ..
    } = &mut *connections;
    for client in clients.iter_mut().filter(|client| client.died_for_good) {
        let world = worlds.of(client.world);
        let why = "died on Ironman";
        super::delete_character::delete_character(
            client,
            world,
            accounts,
            options.difficulties,
            why,
        );
    }
    crate::sites::wake_killed(clients, &mut worlds);
}

/// Every tick: tells everyone on a level whose doors (or furniture put down by
/// hand, herb patches, or trees chopped, felled or grown) have changed, and its
/// mobs; group mates learn what each other found, and everyone's known traps
/// are kept up and told.
pub(crate) fn share_doors(mut connections: ResMut<Connections>, mut worlds: ResMut<ServerWorlds>) {
    for_each_world(&mut connections.clients, &mut worlds, |clients, world| {
        crate::sites::share_furniture(clients, world);
        crate::sites::share_benches(clients, world);
        super::group::share_found(clients);
        crate::sites::share_doors(clients, world);
        crate::sites::traps::keep_known_traps(clients, world);
        crate::sites::share_plants(clients, world);
        crate::sites::grow_trees(clients, world);
        crate::sites::share_trees(clients, world);
        crate::sites::sync_campfires(clients, world);
        crate::sites::sync_spell_marks(clients, world);
        crate::sites::tell_weather(clients, world);
        crate::sites::inn::share_inn_mess(clients, world);
        crate::sites::inn::tell_welcomes(clients, world);
    });
}

/// Every tick: tells everyone who has come into or gone out of their sight, or
/// moved. Who is on a level stays while it is in use. Everyone in the Hall can
/// see each other, whichever world they came from.
pub(crate) fn sync_entities(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) {
    let in_hall = crate::entities::in_hall(&mut connections.clients, worlds.action_clock().ticks());
    for_each_world(&mut connections.clients, &mut worlds, |clients, world| {
        crate::entities::sync(clients, world, &in_hall);
    });
}

/// Every tick: follows everyone for quests (their log, arriving at places,
/// the markers of the town they are in).
pub(crate) fn follow_quests(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
    options: Res<crate::ServerOptions>,
) {
    let size = options.group_size();
    for_each_world(&mut connections.clients, &mut worlds, |clients, world| {
        crate::quests::follow(clients, world, size);
    });
    // Those met to escort take places in groups on every planet.
    let Connections {
        clients, groups, ..
    } = &mut *connections;
    super::group::recount_all(clients, groups);
    let tutorial = crate::quests::tutorial::follow_tutorial;
    for_each_world(&mut connections.clients, &mut worlds, tutorial);
    // Companions follow everyone too (`companions`).
    for_each_world(
        &mut connections.clients,
        &mut worlds,
        crate::companions::keep,
    );
    // Then everyone is shown theirs and their group's (`companions`).
    crate::companions::tell_shown(&mut connections.clients);
}

/// Every tick: tells everyone what has come to be on the ground under them,
/// and the corpses and blood on their level.
pub(crate) fn sync_ground(mut connections: ResMut<Connections>, mut worlds: ResMut<ServerWorlds>) {
    let now = std::time::Instant::now();
    crate::sites::clear_litter(worlds.home_mut(), now);
    crate::sites::restock_inns(worlds.home_mut(), now);
    for_each_world(&mut connections.clients, &mut worlds, ground::sync);
    for_each_world(&mut connections.clients, &mut worlds, crate::corpses::sync);
    for_each_world(&mut connections.clients, &mut worlds, crate::blood::sync);
}

/// Every tick: tells everyone playing in each world if its time was moved, or has
/// reached a new whole hour (the tide follows it). A client that has gone is
/// noticed when its messages are next read.
pub(crate) fn tell_the_time(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) {
    for_each_world(&mut connections.clients, &mut worlds, |clients, world| {
        let hour = (world.minutes() / MINUTES_PER_HOUR) as u32;
        let moved = std::mem::take(&mut world.clock_moved);
        let new_hour = hour != world.hour;
        world.hour = hour;
        // In the inn they keep their own world's time (`sites::move_inn`).
        let playing =
            |client: &&mut Client| client.phase == Phase::Playing && client.inn.from.is_none();
        for client in clients.iter_mut().filter(playing) {
            if moved {
                client.link.send(&ServerMessage::WorldClock(world.time()));
            }
            if new_hour {
                client.link.send(&ServerMessage::Hour(hour));
            }
        }
    });
}
