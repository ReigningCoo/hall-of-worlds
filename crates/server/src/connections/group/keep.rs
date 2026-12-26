//! Keeping every group honest each tick: members logging in and out, invites
//! lapsing or going with either side, the leader handed to the next member
//! online, members' looks, and the group ending once no member is online or
//! only one is left with nobody invited.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::group::{GroupNews, GroupRefusal, INVITE_SECONDS};
use std::time::{Duration, Instant};

use super::find;
use super::groups::{Group, Groups};
use super::tell::{look_of, refuse, tell, tell_members};
use crate::connections::Client;

/// Ticks between checks of members' looks: about a second.
const LOOKS_EVERY: u32 = ACTION_TICKS_PER_SECOND as u32;

/// Keeps every group, telling members of each change.
pub(super) fn keep_groups(clients: &[Client], groups: &mut Groups, size: u8, now: Instant) {
    groups.since_looks += 1;
    let looks = groups.since_looks >= LOOKS_EVERY;
    if looks {
        groups.since_looks = 0;
    }
    groups.all.retain(|g, group| {
        keep_seats(clients, group, looks);
        keep_invites(clients, group, now);
        let online = group.seats.iter().any(|seat| seat.online);
        if !online || (group.seats.len() < 2 && group.invites.is_empty()) {
            end(clients, group);
            debug!("Group {} ended", g.0);
            return false;
        }
        let leads = |seat: &&super::groups::Seat| seat.id == group.leader && seat.online;
        if !group.seats.iter().any(|seat| leads(&seat)) {
            let next = group.seats.iter().find(|seat| seat.online);
            group.leader = next.expect("someone is online").id;
            group.changed = true;
        }
        if std::mem::take(&mut group.changed) {
            tell_members(clients, group, size);
        }
        true
    });
}

/// Counts the hirelings with each member online again, for the group to be
/// told if any changed.
pub(super) fn count_hirelings(clients: &[Client], groups: &mut Groups) {
    for group in groups.all.values_mut() {
        for seat in &mut group.seats {
            let Some(j) = find(clients, seat.id) else {
                continue;
            };
            let now = crate::companions::hirelings_with(&clients[j]);
            if now != seat.hirelings {
                seat.hirelings = now;
                group.changed = true;
            }
        }
    }
}

/// Who is online now, and (every so often) how they look.
fn keep_seats(clients: &[Client], group: &mut Group, looks: bool) {
    for seat in &mut group.seats {
        let found = find(clients, seat.id);
        if found.is_some() != seat.online {
            seat.online = found.is_some();
            // Coming back, they and the others are told each other's state.
            seat.fresh = seat.online;
            group.changed = true;
        }
        if let Some(j) = found {
            seat.won = clients[j].endgame.saved.won;
        }
        if let Some(j) = found.filter(|_| looks) {
            let look = look_of(&clients[j]);
            if look != seat.look {
                seat.look = look;
                group.changed = true;
            }
        }
    }
}

/// Invites lapse after `INVITE_SECONDS`, or go when either side logs out.
fn keep_invites(clients: &[Client], group: &mut Group, now: Instant) {
    let lapse = Duration::from_secs(INVITE_SECONDS);
    group.invites.retain(|invite| {
        let invitee = find(clients, invite.id);
        let inviter = find(clients, invite.by);
        let lapsed = now.saturating_duration_since(invite.at) >= lapse;
        if invitee.is_some() && inviter.is_some() && !lapsed {
            return true;
        }
        if let Some(j) = invitee {
            tell(&clients[j], GroupNews::Uninvited { by: invite.by });
        }
        if let Some(j) = inviter.filter(|_| lapsed) {
            let name = invite.name.clone();
            refuse(&clients[j], GroupRefusal::Lapsed { name });
        }
        group.changed = true;
        false
    });
}

/// Ends a group: its members online and anyone invited are told.
fn end(clients: &[Client], group: &Group) {
    for seat in &group.seats {
        if let Some(j) = find(clients, seat.id) {
            tell(&clients[j], GroupNews::Ended);
        }
    }
    for invite in &group.invites {
        if let Some(j) = find(clients, invite.id) {
            tell(&clients[j], GroupNews::Uninvited { by: invite.by });
        }
    }
}
