//! Telling players of the bodies on their level, and letting those that
//! have gone go.

use shared::protocol::{ButcherNews, CorpseLook, ServerMessage};

use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::storage::SiteId;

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
        // In the inn, those in their own rooms are in their own copy, as bags
        // are (`ground::tell`).
        let sites: Vec<SiteId> = std::iter::once(place.0).chain(visit.own_rooms()).collect();
        let lying: Vec<CorpseLook> = (sites.into_iter())
            .flat_map(|site| lying_on(world, (site, place.1), now))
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

/// The bodies on this level as they are at `now` (seconds since 1970), those
/// that have gone let go of first.
fn lying_on(world: &mut ServerWorld, (site, index): (SiteId, u32), now: u64) -> Vec<CorpseLook> {
    let level = world.site(site).levels.get(&index);
    let gone = level.is_some_and(|level| {
        (level.corpses.values()).any(|body| body.gone(now, body.holds(&level.ground)))
    });
    if gone {
        let level = world.site_mut(site).levels.entry(index).or_default();
        let ground = &level.ground;
        level
            .corpses
            .retain(|_, body| !body.gone(now, body.holds(ground)));
    }
    let Some(level) = world.site(site).levels.get(&index) else {
        return Vec::new();
    };
    let looks = level.corpses.values().map(|body| CorpseLook {
        loot: body.holds(&level.ground),
        parts: !body.corpse.is_empty(),
        ..body.look.clone()
    });
    looks.collect()
}
