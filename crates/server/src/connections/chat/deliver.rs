//! Delivering the lines checked this tick: said and done ones to everyone
//! playing, tells to the player named (or the speaker is told they aren't
//! online), group lines to the speaker's group online. Each hearer is told
//! where the speaker is from their side.

use shared::chat::{ChatKind, ChatLine, SystemLine, Where};
use shared::name;
use shared::protocol::ServerMessage;
use shared::world::WorldId;

use super::{ChatItems, Kind, Queued, ask::tell};
use crate::connections::for_others::pair;
use crate::connections::group::Groups;
use crate::connections::{Client, Phase};

/// Delivers every client's queued lines, keeping their items' snapshots.
pub(in crate::connections) fn deliver_chat(
    clients: &mut [Client],
    items: &mut ChatItems,
    groups: &Groups,
) {
    for i in 0..clients.len() {
        let queued = std::mem::take(&mut clients[i].chat.queued);
        for line in queued {
            if clients[i].gone {
                break;
            }
            let Queued {
                kind,
                text,
                items: shown,
            } = line;
            items.keep(shown);
            match kind {
                Kind::Say => to_everyone(clients, i, ChatKind::Say, &text),
                Kind::Me => to_everyone(clients, i, ChatKind::Me, &text),
                Kind::Tell(to) => tell_one(clients, i, &to, text),
                Kind::Group => to_group(clients, i, groups, &text),
            }
        }
    }
}

/// The planet a player is on or came from, and whether they are in the Hall
/// or The Way Inn.
fn place(client: &Client) -> (Option<WorldId>, bool) {
    let in_hall = client.visit.is_none() && client.character.hall.is_some();
    let in_inn = client.inn.from.is_some();
    (client.inn.from.or(client.world), in_hall || in_inn)
}

/// The line from `speaker`, as `hearer` is told it.
fn line(speaker: &Client, hearer: &Client, kind: ChatKind, text: String) -> ChatLine {
    let (planet, hall_or_inn) = place(speaker);
    ChatLine {
        kind,
        name: speaker.name.clone(),
        mark: speaker.mark(),
        place: Where::of(planet, hall_or_inn, place(hearer).0),
        text,
        args: Vec::new(),
    }
}

fn playing(client: &Client) -> bool {
    !client.gone && client.phase == Phase::Playing
}

fn to_everyone(clients: &[Client], i: usize, kind: ChatKind, text: &str) {
    let speaker = &clients[i];
    for hearer in clients.iter().filter(|hearer| playing(hearer)) {
        let told = line(speaker, hearer, kind, text.into());
        hearer.link.send(&ServerMessage::Chat(told));
    }
}

/// A tell to the player named `to` (folded as names are), shown back to the
/// speaker as sent.
fn tell_one(clients: &mut [Client], i: usize, to: &str, text: String) {
    let key = name::checked(to).map(|name| name::key(&name));
    let found = key.ok().and_then(|key| {
        let named = |c: &Client| playing(c) && name::key(&c.name) == key;
        clients.iter().position(named)
    });
    let Some(j) = found else {
        let name = to.trim().into();
        tell(&clients[i], SystemLine::NotOnline { name });
        return;
    };
    if i == j {
        let speaker = &clients[i];
        let echo = line(speaker, speaker, ChatKind::TellTo, text.clone());
        speaker.link.send(&ServerMessage::Chat(echo));
        let heard = line(speaker, speaker, ChatKind::TellFrom, text);
        speaker.link.send(&ServerMessage::Chat(heard));
        return;
    }
    let (speaker, hearer) = pair(clients, i, j);
    let heard = line(speaker, hearer, ChatKind::TellFrom, text.clone());
    hearer.link.send(&ServerMessage::Chat(heard));
    let echo = line(hearer, speaker, ChatKind::TellTo, text);
    speaker.link.send(&ServerMessage::Chat(echo));
}

/// A line to the speaker's group: every member playing, the speaker too.
fn to_group(clients: &[Client], i: usize, groups: &Groups, text: &str) {
    let speaker = &clients[i];
    let Some(members) = groups.members_of(speaker.entity_id()) else {
        tell(speaker, SystemLine::NoGroup);
        return;
    };
    let hears = |hearer: &&Client| playing(hearer) && members.contains(&hearer.entity_id());
    for hearer in clients.iter().filter(hears) {
        let told = line(speaker, hearer, ChatKind::Group, text.into());
        hearer.link.send(&ServerMessage::Chat(told));
    }
}
