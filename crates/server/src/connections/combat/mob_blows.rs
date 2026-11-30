//! Mobs' blows on players: told as they begin, fizzle or land, and harming
//! the player where they land (`Fighter::harm` with where both stand).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::{Fighter, Placed};
use shared::protocol::{Landed, ServerMessage};

use super::super::Client;
use super::struck;
use crate::ServerWorld;
use crate::combat::luck;
use crate::entities::MobBlow;

/// Tells players what mobs did to them this tick, harming them, and putting
/// out anyone killed.
pub(crate) fn take_mob_blows(
    clients: &mut [Client],
    world: &mut ServerWorld,
    blows: Vec<MobBlow>,
    tick: u64,
) {
    for blow in blows {
        let target = blow.target();
        let Some(client) = clients.iter_mut().find(|c| c.entity_id() == target) else {
            continue;
        };
        let message = match blow {
            MobBlow::Started {
                mob,
                lands_in,
                ready_in,
                ..
            } => ServerMessage::AbilityStarted {
                who: Some(mob),
                ability: Ability::Attack,
                target: None,
                lands_in,
                ready_in,
            },
            MobBlow::Fizzled { mob, .. } => ServerMessage::AbilityLanded {
                who: Some(mob),
                target: None,
                landed: Landed::Fizzled,
            },
            MobBlow::Landed {
                mob,
                kind,
                attributes,
                wielded,
                guard,
                swing,
                body,
                ..
            } => {
                let attacker = Fighter::mob(kind, &attributes, wielded, &[], guard);
                let placed = client.body(world).map(|target| Placed {
                    attacker: body,
                    target,
                    heading: client.heading,
                });
                let mut rng = luck(tick, mob, target);
                let hit = attacker.harm(&swing, &client.fighter(), placed.as_ref(), &mut rng);
                // Less on Easy, more on Hard and Ironman.
                let harm = client.playing_on().harm_taken(hit.harm);
                let left = struck::struck(client, world, (harm, hit.struck), kind, tick);
                debug!("{mob:?} did {harm:?} to a player, {left} per mille left");
                ServerMessage::AbilityLanded {
                    who: Some(mob),
                    target: None,
                    landed: Landed::Hit {
                        harm,
                        left,
                        struck: hit.struck,
                    },
                }
            }
        };
        client.link.send(&message);
    }
}
