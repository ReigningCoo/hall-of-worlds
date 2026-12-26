//! Doing what a client asked of groups: inviting, cancelling an invite,
//! answering one, removing, promoting, leaving. Inviting, cancelling,
//! removing and promoting are the leader's alone; members, their hirelings and
//! pending invites together never pass the server's limit, so whoever is asked
//! needs room for the hirelings they bring too.

use bevy::prelude::*;
use shared::companion::GroupSlots;
use shared::group::{GroupAsk, GroupNews, GroupRefusal};
use shared::id::Id;
use shared::name;
use std::time::Instant;

use super::groups::{Groups, Invite};
use super::tell::{refuse, seat_of, tell};
use super::{find, playing};
use crate::companions::hirelings_with;
use crate::connections::Client;

/// Does one ask of client `i`'s, or tells it why not.
pub(super) fn answer(
    clients: &mut [Client],
    groups: &mut Groups,
    i: usize,
    ask: GroupAsk,
    size: u8,
    now: Instant,
) {
    let done = match ask {
        GroupAsk::Invite(name) => invite(clients, groups, i, &name, size, now),
        GroupAsk::Cancel(id) => cancel(clients, groups, i, id),
        GroupAsk::Answer { by, allow } => answer_invite(clients, groups, i, (by, allow), size),
        GroupAsk::Remove(id) => remove(clients, groups, i, id),
        GroupAsk::Promote(id) => promote(clients, groups, i, id),
        GroupAsk::Leave => leave(clients, groups, i),
    };
    if let Err(why) = done {
        refuse(&clients[i], why);
    }
}

/// The group client `i` leads, or why it may not act for one.
fn led_by(
    clients: &[Client],
    groups: &Groups,
    i: usize,
) -> Result<shared::group::GroupId, GroupRefusal> {
    let me = clients[i].entity_id();
    let g = groups.of(me).ok_or(GroupRefusal::NoGroup)?;
    match groups.all[&g].leader == me {
        true => Ok(g),
        false => Err(GroupRefusal::NotLeader),
    }
}

/// Invites the player called `name` (folded as names are), founding a group
/// led by client `i` if it is in none.
fn invite(
    clients: &mut [Client],
    groups: &mut Groups,
    i: usize,
    name: &str,
    size: u8,
    now: Instant,
) -> Result<(), GroupRefusal> {
    let key = name::checked(name).map(|name| name::key(&name));
    let found = key.ok().and_then(|key| {
        let named = |c: &Client| playing(c) && name::key(&c.name) == key;
        clients.iter().position(named)
    });
    let not_online = || GroupRefusal::NotOnline {
        name: name.trim().into(),
    };
    let j = found.ok_or_else(not_online)?;
    if i == j {
        return Err(GroupRefusal::Yourself);
    }
    let (me, them) = (clients[i].entity_id(), clients[j].entity_id());
    let theirs = clients[j].name.clone();
    let mine = groups.of(me);
    if mine.is_some() {
        led_by(clients, groups, i)?;
    }
    if groups.of(them).is_some() {
        return Err(GroupRefusal::InGroup { name: theirs });
    }
    if groups.invited_to(them).is_some() {
        return Err(GroupRefusal::Invited { name: theirs });
    }
    let slots = match mine {
        Some(g) => groups.all[&g].slots(),
        None => GroupSlots {
            players: 1,
            hirelings: hirelings_with(&clients[i]),
            ..GroupSlots::default()
        },
    };
    if !fits(slots, &clients[j], size) {
        return Err(GroupRefusal::Full { size });
    }
    let g = match mine {
        Some(g) => g,
        None => {
            // An invite waiting for them goes: they lead a group of their own now.
            drop_invite_of(clients, groups, me);
            groups.found(seat_of(&clients[i]))
        }
    };
    let group = groups.all.get_mut(&g).expect("found above");
    group.invites.push(Invite {
        id: them,
        name: theirs,
        by: me,
        at: now,
    });
    group.changed = true;
    let name = clients[i].name.clone();
    tell(&clients[j], GroupNews::Invited { by: me, name });
    info!(
        "{} invited {} into group {}",
        clients[i].in_log(),
        clients[j].in_log(),
        g.0
    );
    Ok(())
}

/// Whether `client` and the hirelings with them fit in a group of `size` at
/// most with these places taken.
fn fits(slots: GroupSlots, client: &Client, size: u8) -> bool {
    let brings = hirelings_with(client).saturating_add(1);
    slots.used().saturating_add(brings) <= size
}

/// Takes away any invite waiting for `id`, telling them.
fn drop_invite_of(clients: &[Client], groups: &mut Groups, id: Id) {
    let Some(g) = groups.invited_to(id) else {
        return;
    };
    let group = groups.all.get_mut(&g).expect("found above");
    let at = group.invites.iter().position(|invite| invite.id == id);
    let invite = group.invites.remove(at.expect("invited"));
    group.changed = true;
    if let Some(j) = find(clients, id) {
        tell(&clients[j], GroupNews::Uninvited { by: invite.by });
    }
}

/// Cancels the leader's group's invite of `id`.
fn cancel(clients: &[Client], groups: &mut Groups, i: usize, id: Id) -> Result<(), GroupRefusal> {
    let g = led_by(clients, groups, i)?;
    if groups.invited_to(id) != Some(g) {
        return Err(GroupRefusal::NoInvite);
    }
    drop_invite_of(clients, groups, id);
    Ok(())
}

/// Client `i`'s answer to the invite from `by`: allowing joins their group,
/// unless their hirelings no longer fit, which both are told.
fn answer_invite(
    clients: &[Client],
    groups: &mut Groups,
    i: usize,
    (by, allow): (Id, bool),
    size: u8,
) -> Result<(), GroupRefusal> {
    let me = clients[i].entity_id();
    let g = groups.invited_to(me).ok_or(GroupRefusal::NoInvite)?;
    let group = groups.all.get_mut(&g).expect("found above");
    let at = (group.invites.iter()).position(|invite| invite.id == me && invite.by == by);
    group.invites.remove(at.ok_or(GroupRefusal::NoInvite)?);
    group.changed = true;
    if allow && !fits(group.slots(), &clients[i], size) {
        if let Some(j) = find(clients, by) {
            refuse(&clients[j], GroupRefusal::Full { size });
        }
        return Err(GroupRefusal::Full { size });
    }
    if allow {
        group.seats.push(seat_of(&clients[i]));
        info!("{} joined group {}", clients[i].in_log(), g.0);
    } else if let Some(j) = find(clients, by) {
        let name = clients[i].name.clone();
        refuse(&clients[j], GroupRefusal::Denied { name });
    }
    Ok(())
}

/// Removes member `id` from the group client `i` leads.
fn remove(
    clients: &mut [Client],
    groups: &mut Groups,
    i: usize,
    id: Id,
) -> Result<(), GroupRefusal> {
    let g = led_by(clients, groups, i)?;
    if id == clients[i].entity_id() {
        return Err(GroupRefusal::Yourself);
    }
    let group = groups.all.get_mut(&g).expect("found above");
    let at = group.seats.iter().position(|seat| seat.id == id);
    group.seats.remove(at.ok_or(GroupRefusal::NotMember)?);
    group.changed = true;
    if let Some(j) = find(clients, id) {
        tell(&clients[j], GroupNews::Ended);
        clients[j].note_left();
        info!("{} was removed from group {}", clients[j].in_log(), g.0);
    }
    Ok(())
}

/// Makes member `id`, who must be online, the leader of client `i`'s group.
fn promote(clients: &[Client], groups: &mut Groups, i: usize, id: Id) -> Result<(), GroupRefusal> {
    let g = led_by(clients, groups, i)?;
    if id == clients[i].entity_id() {
        return Err(GroupRefusal::Yourself);
    }
    let group = groups.all.get_mut(&g).expect("found above");
    let seat = group.seat(id).ok_or(GroupRefusal::NotMember)?;
    if !seat.online {
        let name = seat.name.clone();
        return Err(GroupRefusal::NotOnline { name });
    }
    group.leader = id;
    group.changed = true;
    Ok(())
}

/// Client `i` leaves its group; a leader leaving hands it on (`keep.rs`).
fn leave(clients: &mut [Client], groups: &mut Groups, i: usize) -> Result<(), GroupRefusal> {
    let me = clients[i].entity_id();
    let g = groups.of(me).ok_or(GroupRefusal::NoGroup)?;
    let group = groups.all.get_mut(&g).expect("found above");
    group.seats.retain(|seat| seat.id != me);
    group.changed = true;
    tell(&clients[i], GroupNews::Ended);
    clients[i].note_left();
    info!("{} left group {}", clients[i].in_log(), g.0);
    Ok(())
}
