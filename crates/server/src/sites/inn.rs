//! The Way Inn (`shared::inn`) as a site: into it by walking off the Hall's
//! edge at a hidden way-in, arriving inside its entrance door whichever side
//! they came from; out by stepping onto that door, onto the walkway opposite
//! the gate their Astrolabe is set to (`Client::inn_exit`).
//!
//! One inn for every world, in instances (`SiteId::InnInstance`) of at most
//! `MOST_IN_ONE` players kept by the home world (`moving.rs`); no fighting
//! anywhere in it (`peace.rs`); things left lying in its public rooms cleared
//! after a while (`litter.rs`); players' own rooms upstairs each their own
//! copy (`own_room.rs`); its racks, fires, hearths and treasury stocked as
//! each instance's floors are made, the racks refilling (`stock.rs`); its
//! patrons (`folk`); its lower floor a copy for each group (`lower.rs`). Going in and out are asked for here and done
//! once a client's messages have been read (`move_inn`), as they need every
//! world and everyone else in the inn.

use bevy::prelude::*;
use shared::hall;
use shared::inn;
use shared::poi::Poi;
use shared::protocol::ClientMessage;
use shared::spot::Spot;
use shared::world::WorldId;

use super::enter::dev_poi;
use super::{NewVisit, place_name_of};
use crate::connections::Client;
use crate::storage::VisitSave;
use crate::{ServerWorld, hall as server_hall};
use shared::protocol::LevelKind;

pub(crate) mod first_exit;
mod folk;
mod gather;
mod keep_safe;
mod litter;
mod lower;
mod moving;
mod own_furniture;
mod own_room;
mod peace;
mod room_open;
mod stock;
mod take_back;
mod tiers;
mod waking;

pub(crate) use folk::{
    InnFolks, InnRole, Player, Standing, TALKED_TO, TRADING, hold_staff, populate_folk, run_folk,
    run_welcomes, share_inn_mess, tell_welcomes, tutorial_read,
};
pub(crate) use gather::moved_in;
pub(crate) use keep_safe::keep_in_own_room;
pub(crate) use litter::{Litter, clear_litter};
pub(crate) use lower::keep_groups_apart;
pub(in crate::sites) use lower::take_lower_stairs;
pub(crate) use moving::{close_empty_inns, move_inn, out_of_inn, wake_killed};
pub(crate) use own_furniture::own_furniture;
pub(in crate::sites) use own_furniture::put_own_furniture;
pub(crate) use own_room::{close_own_room, hidden_in_own_room, keep_own_room};
pub(crate) use peace::refuses_harm;
pub(in crate::sites) use room_open::may_be_at;
pub(in crate::sites) use stock::stock_inn;
pub(crate) use stock::{Restocked, restock_inns};
pub(in crate::sites) use tiers::open_own_door;
pub(crate) use tiers::{barred, current_door, in_own_room, own_door, owns_door};
pub(in crate::sites) use waking::gate_after_death;

/// Where a client is with the inn.
#[derive(Debug, Default)]
pub(crate) struct InnState {
    /// Into or out of it, done once its messages this tick have been read, as
    /// that needs every world and everyone else in the inn (`move_inn`).
    pub(crate) moving: Option<InnMove>,
    /// While in it, kept by the home world (`Client::world` then): the world
    /// they came into the Hall from, where they are saved and go back to.
    pub(crate) from: Option<WorldId>,
    /// While on the lower floor: the instance they went down from, which
    /// keeps their place (`lower.rs`).
    pub(crate) above: Option<u32>,
    /// A dev tool asked for in it, answered once they are out in their own
    /// world (`answer_dev`).
    pub(crate) after: Option<ClientMessage>,
    /// What is in their own rooms upstairs (`own_room.rs`), as saved with
    /// the character: kept by the home world while they are in the inn.
    pub(crate) room: crate::storage::LevelSave,
    /// The own rooms they have (`shared::inn::RoomTiers`), as saved with the
    /// character: bought from Garrick or the bar
    /// (`quests::tutorial`'s `rooms.rs`).
    pub(crate) tiers: shared::inn::RoomTiers,
    /// A new character on their way in for the first time: welcomed in
    /// their room by Garrick, who tells them about the inn
    /// (`Tutorial::WayInn`).
    pub(crate) welcome: bool,
    /// The floor and the mess marks' version it was last told (`folk`'s
    /// `share_inn_mess`).
    pub(crate) mess_told: Option<((crate::storage::SiteId, u32), u64)>,
    /// Garrick's quests (`quests::tutorial`), wherever they are: as saved,
    /// and what the client was last told of them.
    pub(crate) tutorial: crate::quests::TutorialState,
}

/// Going into or out of the inn, done by `move_inn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InnMove {
    /// Into an instance: inside its entrance, or (`at`, coming back to a
    /// save or a debug report's place) onto this floor and spot.
    In { at: Option<(u32, Spot)> },
    /// Out into the Hall (`Client::inn_exit`).
    Out,
    /// Killed: into an instance, waking by the bed in their own room.
    Wake,
    /// Down the kitchen's stairs, into their group's lower floor.
    Down,
    /// Back up them.
    Up,
}

/// The made-up poi standing for the inn, which is behind none: where the
/// player stands on the world map, of `inn::KIND`.
pub(crate) fn inn_poi(client: &Client) -> Poi {
    dev_poi(client, inn::KIND, 0)
}

/// What a level of `new` is told as, and its place's name: the inn's own
/// kind with none, else its poi's.
pub(super) fn kind_and_name(world: &ServerWorld, new: &NewVisit) -> (LevelKind, Option<String>) {
    if new.id.is_inn() {
        return (LevelKind::Inn, None);
    }
    (
        LevelKind::Poi(new.site.kind()),
        place_name_of(world, &new.poi),
    )
}

/// Walking off the Hall's edge (`ClientMessage::UseExit` there): into the inn if
/// they stand in front of a way in (`hall::inn_way_behind`), else refused. An
/// Astrolabe not yet set is set to the gate opposite, so they come out here.
pub(crate) fn enter_from_hall(client: &mut Client) -> bool {
    let Some(at) = client.character.hall.filter(|_| client.visit.is_none()) else {
        warn!("A client asked to go into the inn from outside the Hall");
        return true;
    };
    let (x, y) = at.cell();
    if hall::inn_way_behind(x, y).is_none() {
        info!("Refused going into the inn from the Hall at ({x}, {y})");
        return true;
    }
    client.set_new_astrolabe(|_| hall::gate_across(x, y));
    client.inn.moving = Some(InnMove::In { at: None });
    true
}

/// Developer tools: into the inn from anywhere (onto `at`, a floor and spot,
/// if given). An Astrolabe not yet set is set to the gate across from where
/// they are in the Hall, or (anywhere else) the one `DevToHall` would take
/// them to.
pub(crate) fn dev_to_inn(
    client: &mut Client,
    world: &mut ServerWorld,
    at: Option<(u32, Spot)>,
) -> bool {
    let in_hall = client.character.hall.filter(|_| client.visit.is_none());
    client.set_new_astrolabe(|client| match in_hall.map(Spot::cell) {
        Some((x, y)) => hall::gate_across(x, y),
        None => server_hall::gate_for(client, world, None, None),
    });
    client.inn.moving = Some(InnMove::In { at });
    true
}

/// A new character (`welcome`): into an instance, in their own tier-1 room
/// upstairs (`inn::welcome`), to come out the first time somewhere along the
/// Hall (`first_exit`), and welcomed there by Garrick (`folk`'s
/// `welcome.rs`).
pub(crate) fn start_in_inn(client: &mut Client, world: &ServerWorld) -> bool {
    let Some(id) = client.character_id else {
        return true;
    };
    let gate = first_exit::first_gate(client, world, &id);
    client.set_astrolabe(gate);
    let at = Some((inn::UPSTAIRS, Spot::middle_of(inn::welcome().start)));
    client.inn.moving = Some(InnMove::In { at });
    client.inn.welcome = true;
    true
}

/// Coming back to a save in the inn (`sites::resume`): into an instance, on
/// that floor and spot. A save from before Astrolabes has the tile they came in
/// from instead: theirs is set to the gate across from it.
pub(super) fn back_into_inn(client: &mut Client, saved: VisitSave) -> bool {
    if let Some(came_from) = client.character.inn_return.take() {
        let (x, y) = came_from.cell();
        client.set_new_astrolabe(|_| hall::gate_across(x, y));
    }
    let at = Some((saved.level, saved.position));
    client.inn.moving = Some(InnMove::In { at });
    true
}

/// Whether they are in the inn.
pub(crate) fn in_inn(client: &Client) -> bool {
    client.visit.as_ref().is_some_and(|visit| visit.id.is_inn())
}

/// After a move in a site: on the inn's entrance door, out of it.
pub(crate) fn follow_inn(client: &mut Client) -> bool {
    let out = client
        .visit
        .as_ref()
        .is_some_and(|visit| visit.id.is_inn() && inn::is_way_out(visit.index, visit.position()));
    if out {
        return leave_inn(client);
    }
    true
}

/// Out of the inn, into the Hall (`move_inn`): not while their Astrolabe is
/// set to no gate, which only the first try finds, as it is set back.
pub(crate) fn leave_inn(client: &mut Client) -> bool {
    if client.shut_in_by_astrolabe() {
        return client.tell_shut_in();
    }
    client.inn.moving = Some(InnMove::Out);
    true
}

#[cfg(test)]
mod tests;
