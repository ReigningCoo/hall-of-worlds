//! Telling players of the bodies on their level, and letting those that
//! have gone go.

use shared::protocol::{ButcherNews, CorpseLook, ServerMessage};

use crate::ServerWorld;
use crate::connections::{Client, Phase};

/// What a player was last told of a body: its id, whether it held loot,
/// and whether it had parts left.
pub(crate) type ToldBody = (shared::id::Id, bool, bool);

/// Every tick: each player's level lets its gone bodies go (saving it; what
/// one held stays on the ground, a bag now), and a player is told every body
/// there they have seen (in sight once, as bags are) whenever which ones,
/// or whether they hold loot or parts, changed since they were last told,
/// or they arrived.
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
        let gone = level.is_some_and(|level| {
            (level.corpses.values()).any(|body| body.gone(now, body.holds(&level.ground)))
        });
        if gone {
            let level = world.site_mut(place.0).levels.entry(place.1).or_default();
            let ground = &level.ground;
            level
                .corpses
                .retain(|_, body| !body.gone(now, body.holds(ground)));
        }
        let level = world.site(place.0).levels.get(&place.1);
        let lying: Vec<CorpseLook> = level
            .into_iter()
            .flat_map(|level| {
                level.corpses.values().map(|body| CorpseLook {
                    loot: body.holds(&level.ground),
                    parts: !body.corpse.is_empty(),
                    ..body.look.clone()
                })
            })
            .collect();
        // Those told before on this level stay told; others once in sight.
        let before = (client.ground_told.corpses.as_ref())
            .filter(|(at, _)| *at == place)
            .map(|(_, told)| told.clone())
            .unwrap_or_default();
        let Some(visit) = client.visit.as_mut() else {
            continue;
        };
        let seen: Vec<CorpseLook> = (lying.into_iter())
            .filter(|look| {
                let (x, y) = look.at.cell();
                before.iter().any(|told| told.0 == look.id) || visit.can_see(x, y)
            })
            .collect();
        let told: Vec<ToldBody> = (seen.iter())
            .map(|look| (look.id, look.loot, look.parts))
            .collect();
        let told = Some((place, told));
        if client.ground_told.corpses != told {
            client
                .link
                .send(&ServerMessage::Butcher(ButcherNews::Corpses(seen)));
            client.ground_told.corpses = told;
        }
    }
}
