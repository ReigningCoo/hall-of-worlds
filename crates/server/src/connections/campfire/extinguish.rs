//! A player putting a fire out (`ClientMessage::Extinguish`, FAB menu plan
//! PR 4): the campfire or fireplace faced, burning kindling
//! (`sites::campfires::out_target`). A wind-up of `campfire::extinguish_ticks`, shown
//! as Make Campfire's; when it lands, it is checked again and the fire put
//! out (`sites::campfires::put_out_fire`), everyone who sees it sent it on the next tick
//! (`sites::sync_campfires`). Moving, being harmed or Esc stop it.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::campfire::extinguish_ticks;
use shared::protocol::{Landed, ServerMessage};

use super::super::Client;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::sites::FireTarget;
use crate::sites::campfires::{out_target, put_out_fire};

/// Begins putting out the fire faced, if one burns there and nothing else
/// is winding up: whether the client is still there, and what it cost.
pub(in crate::connections) fn start_out(
    client: &mut Client,
    world: &mut ServerWorld,
) -> (bool, u32) {
    if client.fight.pending.is_some() {
        debug!("Not starting Extinguish: already winding up");
        return (true, 0);
    }
    let target = (client.visit.as_ref()).and_then(|visit| out_target(world, visit, client.heading));
    let Some(target) = target else {
        debug!("Not starting Extinguish: no fire faced that can be put out");
        return (true, 0);
    };
    let lands_in = extinguish_ticks();
    let tick = world.action_clock.ticks();
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Extinguish(target),
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::MakeCampfire,
        target: None,
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    let cost = (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32;
    (stayed, cost)
}

/// The wind-up is over: the fire goes out, if it is still faced and
/// burning. `false` if the client has gone.
pub(in crate::connections) fn land_out(
    client: &mut Client,
    world: &mut ServerWorld,
    target: FireTarget,
) -> bool {
    let left = (client.visit.as_ref())
        .filter(|visit| out_target(world, visit, client.heading) == Some(target))
        .and_then(|visit| put_out_fire(world, visit, target));
    let landed = match left {
        Some(kindling) => Landed::Extinguished {
            kindling: kindling.min(u32::from(u8::MAX)) as u8,
        },
        None => Landed::Fizzled,
    };
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed,
    })
}
