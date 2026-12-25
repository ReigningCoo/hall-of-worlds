//! Who is told of a shot: its shooter, and every player who can see some of
//! its way (as for spells, `cast::seen`), so that nobody learns of what
//! happens behind a wall. Whoever was told it flies is told what becomes of
//! it, wherever that is, so it never hangs in the air for them.

use shared::protocol::{ServerMessage, ShotNews};

use super::InFlight;
use super::fly::Present;
use crate::connections::Client;
use crate::connections::cast::seen::{along, sees};

/// Tells of `shot` flying, out or back.
pub(super) fn tell_flying(clients: &mut [Client], present: &Present, shot: &mut InFlight) {
    let (from, to) = (shot.flight.from, shot.flight.to);
    for player in present.players.iter().flatten().copied() {
        let client = &mut clients[player];
        let id = client.entity_id();
        if shot.watching.contains(&id) {
            continue;
        }
        if id == shot.id.shooter || along(from, to).any(|spot| sees(client, spot)) {
            shot.watching.push(id);
        }
    }
    shot.told = true;
    let news = ShotNews::Flying {
        id: shot.id,
        flight: shot.flight,
        item: Box::new(shot.item.clone()),
    };
    tell_watching(clients, present, shot, news);
}

/// Tells those on the level who were told of `shot` what becomes of it.
pub(super) fn tell_watching(
    clients: &mut [Client],
    present: &Present,
    shot: &InFlight,
    news: ShotNews,
) {
    let message = ServerMessage::Shot(news);
    for player in present.players.iter().flatten().copied() {
        let client = &mut clients[player];
        if shot.watching.contains(&client.entity_id()) {
            client.link.send(&message);
        }
    }
}

#[cfg(test)]
mod tests;
