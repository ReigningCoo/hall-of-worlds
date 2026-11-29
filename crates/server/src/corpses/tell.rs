//! Telling players of the corpses on their level, and letting those that
//! have gone go.

use shared::protocol::{ButcherNews, ServerMessage};

use crate::ServerWorld;
use crate::connections::{Client, Phase};

/// Every tick: each player's level lets its gone corpses go (saving it), and
/// a player is told every corpse there whenever which ones are there changed
/// since they were last told, or they arrived.
pub(crate) fn sync(clients: &mut [Client], world: &mut ServerWorld) {
    let now = crate::quests::unix_now().max(0) as u64;
    for client in clients {
        if client.phase != Phase::Playing {
            continue;
        }
        let Some(visit) = client.visit.as_ref() else {
            continue;
        };
        let place = (visit.id(), visit.index());
        let level = world.site(place.0).levels.get(&place.1);
        let corpses = level.map(|level| &level.corpses);
        if corpses.is_some_and(|corpses| corpses.values().any(|c| c.gone(now))) {
            let level = world.site_mut(place.0).levels.entry(place.1).or_default();
            level.corpses.retain(|_, corpse| !corpse.gone(now));
        }
        let level = world.site(place.0).levels.get(&place.1);
        let lying: Vec<_> = level
            .into_iter()
            .flat_map(|level| level.corpses.values())
            .collect();
        let ids: Vec<_> = lying.iter().map(|corpse| corpse.look.id).collect();
        let told = Some((place, ids));
        if client.ground_told.corpses != told {
            let looks = lying.iter().map(|corpse| corpse.look.clone()).collect();
            client
                .link
                .send(&ServerMessage::Butcher(ButcherNews::Corpses(looks)));
            client.ground_told.corpses = told;
        }
    }
}
