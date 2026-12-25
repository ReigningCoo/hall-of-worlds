//! What players in The Way Inn ask of their own world's quests: giving one up
//! and the whole log. The home world keeps everyone in the inn, so these are
//! answered once every client's messages this tick have been read, as another
//! planet's log is (`planet_log`), by the world each came from. That stays
//! open while they are in the inn.

use super::ask::answer;
use crate::ServerWorlds;
use crate::connections::{Client, Phase};

/// Answers what each client asked in the inn this tick.
pub(crate) fn answer_from_inn(clients: &mut [Client], worlds: &mut ServerWorlds) {
    for client in clients.iter_mut() {
        let asked = client.quest_seen.take_from_inn();
        if client.is_gone() || client.phase != Phase::Playing {
            continue;
        }
        for ask in asked {
            // A client gone is noticed when its messages are next read.
            let _ = answer(client, worlds.of(client.own_world()), ask);
        }
    }
}
