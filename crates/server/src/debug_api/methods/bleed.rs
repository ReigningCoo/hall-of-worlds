//! `server.bleed`: a bleeding wound laid on a player, or on a mob by them
//! (combat feedback plan PR 5), for checking the effect bar, the numbers and
//! the trail of blood without waiting for a critical.

use bevy::prelude::*;
use serde::Deserialize;
use shared::combat::{Bleed, DamageType, HarmKind, Struck};
use shared::hit_location::PartKind;
use shared::id::Id;
use shared::vitals::Points;

use super::super::{BrpResult, Value, json, params, refused};
use crate::entities::{Harmer, bleed_mob};
use crate::{Connections, ServerWorlds};

#[derive(Deserialize)]
pub(super) struct BleedParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// The critical hit's harm, in points: 5 s of bleeding a point.
    harm: u32,
    /// The weapon skill it was struck with, as a percentage (100 if not
    /// given): what it bleeds a second.
    skill: Option<u64>,
    /// A mob on the player's level to wound instead, by id, as from them.
    mob: Option<String>,
}

/// `server.bleed { "harm": 4, "skill": 60 }`: lays the wound a critical cut of
/// that harm would leave, on the player or the mob; answers how long it
/// bleeds and how much a second.
pub(super) fn bleed(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let BleedParams {
        player,
        harm,
        skill,
        mob,
    } = params(request)?;
    let client = (connections.clients_mut().get_mut(player))
        .ok_or_else(|| refused(format!("no player {player}")))?;
    let world = worlds.of(client.world);
    let now = world.action_clock.ticks();
    let struck = Some(Struck {
        part: PartKind::Chest,
        side: None,
        damage: DamageType::Cut,
    });
    let wound = Bleed::of(true, struck, Points::whole(harm), skill.unwrap_or(100), now)
        .ok_or_else(|| refused("that would not bleed".to_owned()))?;
    match mob {
        None => {
            let me = client.entity_id();
            client.lay_bleeding(Some(wound), me, now);
        }
        Some(text) => {
            let id = Id::parse(&text).ok_or_else(|| refused(format!("no id {text}")))?;
            let visit =
                (client.visit.as_ref()).ok_or_else(|| refused("not on a level".to_owned()))?;
            let by = Harmer {
                id: client.entity_id(),
                position: visit.position(),
                kind: client.inventory.creature,
                member: None,
                struck: None,
                critical: true,
                how: HarmKind::Blow,
            };
            let at = (visit.population(), visit.index());
            if !bleed_mob(world, at, id, Some(wound), by) {
                return Err(refused(format!("no mob {text} here")));
            }
        }
    }
    let seconds = wound.until.saturating_sub(now) / 20;
    Ok(json!({ "seconds": seconds, "per_second_milli": wound.per_second.milli() }))
}
