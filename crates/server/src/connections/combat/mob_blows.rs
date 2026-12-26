//! Mobs' blows on players: told as they begin, fizzle or land, and harming
//! the player where they land (`Fighter::harm` with where both stand), with
//! the player's Defence lowered while out of position, and leaving the mob out
//! of position after a blow off its natural zone; a venomous bite or sting
//! poisons them (`venom`), a constrictor's coils hold them (`coils`).

use bevy::prelude::*;
use shared::combat::{Bleed, Fighter, HarmKind, Placed, Wielded};
use shared::durability::Striking;
use shared::protocol::{Landed, ServerMessage};

use super::super::Client;
use super::struck;
use crate::ServerWorld;
use crate::combat::luck;
use crate::entities::{MobBlow, mob_grips, mob_out_of_position};

#[path = "coils.rs"]
mod coils;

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
        let landed = matches!(blow, MobBlow::Landed { .. });
        if landed && (client.visit.is_none() || client.died_on(tick)) {
            continue;
        }
        let message = match blow {
            MobBlow::Started {
                mob,
                ability,
                lands_in,
                ready_in,
                ..
            } => ServerMessage::AbilityStarted {
                who: Some(mob),
                ability,
                target: None,
                lands_in,
                ready_in,
            },
            MobBlow::Fizzled { mob, .. } => ServerMessage::AbilityLanded {
                who: Some(mob),
                target: None,
                landed: Landed::Fizzled,
            },
            // What it shot is told as it flies (`shoot::mob`).
            MobBlow::Loosed { mob, .. } => ServerMessage::AbilityLanded {
                who: Some(mob),
                target: None,
                landed: Landed::Loosed,
            },
            MobBlow::Landed {
                mob,
                kind,
                attributes,
                wielded,
                guard,
                skills,
                swing,
                body,
                ..
            } => {
                let mut attacker = Fighter::mob(kind, &attributes, *wielded, &[], guard);
                attacker.skills = skills.as_deref();
                let placed = client.body(world).map(|target| Placed {
                    attacker: body,
                    target,
                    heading: client.heading,
                });
                let mut rng = luck(tick, mob, target);
                let hit = attacker.harm(&swing, &client.defender(tick), placed.as_ref(), &mut rng);
                // It struck on the player's level.
                if let Some(visit) = client.visit.as_ref() {
                    mob_out_of_position(world, visit.population(), mob, hit.natural, tick);
                }
                // Their armour, shield or parrying weapon wears by it
                // (durability plan PR 3), by an ooze's acid more (Bestiary PR 14).
                let by = Striking::blow(&swing.weapon, hit.struck).of_kind(kind);
                let parried = Wielded::item_of(&client.inventory, false);
                let owed = &mut client.activity.wear_owed;
                if (client.inventory).wear_struck(owed, &hit.met, by, parried) {
                    client.send_inventory();
                }
                // A hidden part met for the first time this fight, or a critical
                // by skill.
                let critical = client
                    .fight
                    .critical(mob, (false, hit.hidden, hit.skilled), tick);
                let harm = shared::combat::critical_harm(hit.harm, critical);
                // A critical cut or stab may leave them bleeding (combat
                // feedback plan PR 5).
                let bleed = Bleed::of(critical.is_some(), hit.struck, harm, hit.skill, tick);
                // Less on Easy, more on Hard and Ironman.
                let harm = client.playing_on().harm_taken(harm);
                let critical = critical.is_some();
                let at = (harm, hit.struck, hit.shield);
                let left = struck::struck(client, world, at, (kind, critical), tick);
                if left > 0 {
                    super::bleed::lay_bleeding(client, bleed, mob, tick);
                }
                // A venomous bite or sting (Bestiary plan PR 10).
                let damage = hit.struck.map(|struck| struck.damage);
                super::venom::venom_in(client, (kind, &swing), (damage, harm, left), tick);
                // A constrictor's coils (PR 13).
                let snake = (kind, attributes.strength, &swing);
                let held = coils::coils_in(client, snake, (hit.struck.is_some(), left), tick);
                if let (Some(until), Some(visit)) = (held, client.visit.as_ref()) {
                    mob_grips(world, visit.population(), mob, (target, until));
                }
                debug!("{mob:?} did {harm:?} to a player, {left} per mille left");
                ServerMessage::AbilityLanded {
                    who: Some(mob),
                    target: None,
                    landed: Landed::Hit {
                        harm,
                        left,
                        struck: hit.struck,
                        critical,
                        kind: HarmKind::Blow,
                    },
                }
            }
        };
        client.link.send(&message);
    }
}
