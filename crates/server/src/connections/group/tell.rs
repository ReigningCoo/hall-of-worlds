//! Telling players of their group: its members as they are now, and news.

use shared::facing::Heading;
use shared::group::{GroupNews, GroupRefusal, Member};
use shared::livestock::Stage;
use shared::mob::EntityLook;
use shared::protocol::ServerMessage;
use shared::sheet::Feeling;

use super::groups::{Group, Seat};
use super::{find, playing};
use crate::connections::Client;

/// Tells a client some news, if it is still playing.
pub(super) fn tell(client: &Client, news: GroupNews) {
    if playing(client) {
        client.link.send(&ServerMessage::Group(news));
    }
}

/// Tells a client why its ask came to nothing.
pub(super) fn refuse(client: &Client, why: GroupRefusal) {
    tell(client, GroupNews::Refused(why));
}

/// A new member's seat, from their client.
pub(super) fn seat_of(client: &Client) -> Seat {
    Seat {
        id: client.entity_id(),
        name: client.name.clone(),
        look: look_of(client),
        online: true,
        won: client.endgame.saved.won,
        hirelings: crate::companions::hirelings_with(client),
        effects_told: None,
        fresh: true,
    }
}

/// How a member looks, for their picture (`Member::look`).
pub(super) fn look_of(client: &Client) -> EntityLook {
    EntityLook {
        id: client.entity_id(),
        kind: client.inventory.creature,
        gender: client.sheet.gender,
        name: Some(client.name.clone()),
        appearance: client.sheet.appearance.clone(),
        feeling: Feeling::None,
        x: 0,
        y: 0,
        worn: client.inventory.shown(),
        mark: client.mark(),
        heading: Heading::SOUTH,
        boss: None,
        rank: None,
        void: false,
        stage: Stage::Adult,
        light: 0,
        never_trades: false,
        sneaking: false,
        title: None,
        size: None,
        flight: None,
        asleep: false,
        gripping: false,
        companion: None,
        health: shared::mob::HealthSeen::FULL,
    }
}

/// The group as its members are told it.
pub(super) fn members(group: &Group, size: u8) -> GroupNews {
    let member = |seat: &Seat| Member {
        id: seat.id,
        name: seat.name.clone(),
        look: seat.look.clone(),
        online: seat.online,
        hirelings: seat.hirelings,
    };
    GroupNews::Members {
        leader: group.leader,
        members: group.seats.iter().map(member).collect(),
        invited: (group.invites.iter())
            .map(|invite| (invite.id, invite.name.clone()))
            .collect(),
        size,
    }
}

/// Tells every member online of the group as it is now.
pub(super) fn tell_members(clients: &[Client], group: &Group, size: u8) {
    let news = members(group, size);
    for seat in &group.seats {
        if let Some(j) = find(clients, seat.id) {
            tell(&clients[j], news.clone());
        }
    }
}
