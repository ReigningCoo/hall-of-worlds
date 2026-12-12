//! Telling members of each other's Health, Mana and effects: whenever a
//! member's own client is sent its Health and Mana, whenever their effects
//! change, and everything at once when they join or come online.

use shared::group::GroupNews;
use shared::id::Id;
use shared::protocol::ServerMessage;

use super::find;
use super::groups::{Groups, Seat};
use crate::connections::Client;

/// Tells every group's members online of each other's changes this tick.
pub(super) fn share(clients: &mut [Client], groups: &mut Groups, now: u64) {
    for group in groups.all.values_mut() {
        let online: Vec<(usize, Id)> = (group.seats.iter())
            .filter_map(|seat| find(clients, seat.id).map(|j| (j, seat.id)))
            .collect();
        // Someone new hears everyone's effects: all are told again.
        if group.seats.iter().any(|seat| seat.fresh) {
            group
                .seats
                .iter_mut()
                .for_each(|seat| seat.effects_told = None);
        }
        for seat in &mut group.seats {
            let Some(a) = find(clients, seat.id) else {
                continue;
            };
            let others = online.iter().filter(|(j, _)| *j != a);
            if clients[a].group.vitals_sent || seat.fresh {
                let vitals = vitals_of(&clients[a], now);
                others
                    .clone()
                    .for_each(|&(j, _)| _ = clients[j].link.send(&vitals));
            }
            if seat.fresh {
                // The newcomer is told everyone else's Health and Mana.
                for &(j, _) in others.clone() {
                    let vitals = vitals_of(&clients[j], now);
                    clients[a].link.send(&vitals);
                }
                seat.fresh = false;
            }
            share_effects(clients, seat, a, &online);
        }
    }
    for client in clients.iter_mut() {
        client.group.vitals_sent = false;
    }
}

/// A member's Health and Mana, as the others are told them.
fn vitals_of(client: &Client, now: u64) -> ServerMessage {
    let (health, mana) = client.told_vitals(now);
    ServerMessage::Vitals {
        who: Some(client.entity_id()),
        health,
        mana,
    }
}

/// Tells the others member `a`'s effects if they have changed since last
/// told (or someone is new, above).
fn share_effects(clients: &[Client], seat: &mut Seat, a: usize, online: &[(usize, Id)]) {
    let effects = &clients[a].sheet.effects.0;
    if seat.effects_told.as_ref() == Some(effects) {
        return;
    }
    let news = GroupNews::Effects {
        who: seat.id,
        effects: effects.clone(),
    };
    for &(j, _) in online.iter().filter(|(j, _)| *j != a) {
        clients[j].link.send(&ServerMessage::Group(news.clone()));
    }
    seat.effects_told = Some(effects.clone());
}
