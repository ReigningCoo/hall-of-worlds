//! Reading each client's messages, acting on queued steps, and joining a world.

use bevy::prelude::*;
use shared::protocol::ServerMessage;
use shared::role::Permission;
use shared::world::WorldId;

use super::moving::change_world;
use super::{Client, Connections, Phase, chat, look_up, welcome};
use crate::accounts::Accounts;
use crate::oidc::Logins;
use crate::sites;
use crate::{ServerOptions, ServerWorld, ServerWorlds};

mod act;
mod forgotten;
mod inn_moves;
mod moves;
mod read;
mod searching;
mod sneaking;
mod teleport;
mod training;
mod trap_work;

pub(super) use act::act;
use forgotten::put_out_of_forgotten_sites;
use inn_moves::moved_in_or_out;
use read::read_messages;
pub(crate) use sneaking::Sneak;

/// Answers every message that has arrived, and forgets clients that have
/// gone (or were refused), saving them first.
pub(crate) fn handle_messages(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
    options: Res<ServerOptions>,
    logins: Option<Res<Logins>>,
) {
    let Connections {
        clients,
        accounts,
        chat_items,
        groups,
    } = &mut *connections;
    for i in 0..clients.len() {
        let client = &mut clients[i];
        if client.gone {
            continue;
        }
        let world = worlds.of(client.world);
        let stay = read_messages(client, world, accounts, &options, logins.as_deref())
            // Its queue once it has been welcomed (below).
            && (client.phase == Phase::Joining || keep_going(client, world, &options));
        let stay =
            stay && match client.going_to.take() {
                Some(going) => change_world(client, &mut worlds, going, &options),
                None => true,
            } && match client.going_place.take() {
                Some(ask) => super::go_to_place::go_to_place(client, &mut worlds, ask, &options),
                None => true,
            };
        if !stay {
            client.disconnect(worlds.of(client.world));
        } else if client.phase == Phase::Joining
            && !join(clients, i, &mut worlds, accounts, &options)
        {
            let world = clients[i].world;
            clients[i].disconnect(worlds.of(world));
        }
        if !clients[i].gone && !moved_in_or_out(clients, i, &mut worlds, accounts, &options) {
            let world = clients[i].world;
            clients[i].disconnect(worlds.of(world));
        }
        // The places their hirelings take, before the next one hires.
        super::group::recount(clients, i);
        let world = clients[i].world;
        put_out_of_forgotten_sites(clients, i, worlds.of(world));
        // Before anyone's next save.
        super::leaving::drop_deleted(clients, &mut worlds, accounts);
    }
    sites::close_empty_inns(clients, &mut worlds);
    super::cast::run_casts(clients, &mut worlds);
    super::combat::fly_shots(clients, &mut worlds);
    super::for_others::do_for_others(clients, &mut worlds);
    super::trade::do_deals(clients, &mut worlds);
    chat::deliver_chat(clients, chat_items, groups);
    let tick = worlds.action_clock().ticks();
    super::group::do_groups(clients, groups, tick, options.group_size());
    sites::inn::keep_groups_apart(clients, &mut worlds);
    crate::quests::note_copies(clients, &mut worlds);
    look_up::answer_look_ups(clients, &mut worlds, chat_items);
    crate::quests::answer_from_inn(clients, &mut worlds);
    crate::quests::answer_planet_logs(clients, &mut worlds);
    super::role_ask::refresh_roles(clients, accounts, &mut worlds);
    accounts.forget_new_guests(|id| clients.iter().any(|c| !c.gone && c.account == Some(id)));
    super::combat::let_go_of_gone(clients, &mut worlds);
    clients.retain(|client| !client.gone);
}

/// Does what a client has queued, and what time brings them. `false` if it has
/// gone or should.
fn keep_going(client: &mut Client, world: &mut ServerWorld, options: &ServerOptions) -> bool {
    super::combat::land_ability(client, world)
        && act(client, world, options.group_size())
        && client.look_round()
        && client.send_position()
        && client.may_wait(world.action_clock.ticks())
        && (client.phase != Phase::Playing || {
            let now = world.action_clock.ticks();
            client.keep_time(world, options.idle_minutes)
                && client.keep_alcohol(now)
                && client.keep_vitals(now)
                && client.keep_search(world, now)
                && {
                    super::combat::die_of_poison(client, world, now);
                    super::combat::bleed(client, world, now);
                    true
                }
                && super::strength_room::fit_to_strength(client, world)
        })
}

/// Welcomes client `i`, whose character is decided. Anyone else playing that
/// account or character is disconnected first (and saved, so the character
/// loads as they left it): the newest connection wins, for coming back after a
/// connection drops before the server has noticed. One character per account
/// is online at a time. On a full server, one who has just made a character is
/// told so and may try again; anyone else is turned away. `false` if the client
/// has gone.
pub(super) fn join(
    clients: &mut [Client],
    i: usize,
    worlds: &mut ServerWorlds,
    accounts: &mut Accounts,
    options: &ServerOptions,
) -> bool {
    let account = clients[i].account;
    let character = clients[i].character_id;
    let same = |other: &Client| {
        let same_account = account.is_some() && other.account == account;
        same_account || other.character_id == character
    };
    // Not their own older connection, whose place they take.
    let playing = clients
        .iter()
        .filter(|other| !other.gone && other.phase == Phase::Playing && !same(other))
        .count();
    if options.player_limit > 0
        && !clients[i].may(Permission::PastPlayerLimit)
        && playing >= options.player_limit.into()
    {
        info!("A player was turned away: the server is full");
        return clients[i].turn_away_full(accounts);
    }
    for (j, other) in clients.iter_mut().enumerate() {
        if j != i && !other.gone && other.phase == Phase::Playing && same(other) {
            let who = account.map_or_else(|| other.in_log(), |id| format!("Account {}", id.0));
            info!("{who} connected again: dropping the older connection");
            other.link.send(&ServerMessage::Refused(
                "this account is playing somewhere else now".into(),
            ));
            other.disconnect(worlds.of(other.world));
        }
    }
    if let (Some(account), Some(character)) = (&account, &character)
        && let Err(error) = accounts.played(account, character)
    {
        return clients[i].refuse_for_saves(&error);
    }
    if let Some(character) = &character {
        clients[i].name = accounts.character_name(character).unwrap_or_default();
    }
    let Some(world) = world_for(&mut clients[i], worlds) else {
        return false;
    };
    clients[i].world = Some(world);
    let world = worlds.of(Some(world));
    let stays = welcome(&mut clients[i], world, options);
    // At once, so that a character on an account always has a save.
    if stays {
        clients[i].save(world);
    }
    stays
}

/// The world a joining character is in: the one their save says, opened if
/// need be, or the home for someone new or whose world can't be run (which is
/// logged). `None` if saves can't be reached, when the client is refused.
fn world_for(client: &mut Client, worlds: &mut ServerWorlds) -> Option<WorldId> {
    let id = client.character_id.expect("decided before joining");
    let saved = worlds.home().storage.character_world(&id);
    let found = saved.and_then(|world| match world {
        Some(world) => worlds.open_saved(world),
        None => Ok(None),
    });
    match found {
        Ok(found) => Some(found.unwrap_or(worlds.home_id())),
        Err(error) => {
            client.refuse_for_saves(&error);
            None
        }
    }
}
