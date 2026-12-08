//! A player bashing with the shield held (`Ability::Bash`, shields plan PR 7):
//! at the target if it is in sight and reach, an unarmed blow by the Unarmed
//! skill (`Fighter::bash_harm`) that puts its next action back a little
//! (`stagger_mob`).

use bevy::prelude::*;
use shared::combat::{BASH_STAGGER, Swing};
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};

use super::Client;
use crate::ServerWorld;
use crate::combat::{Act, Pending, ticks_for};
use crate::entities::{StrikeWith, Striker, hit_mob, stagger_mob};

/// Begins a bash at `target`, if a shield is held and it is in sight and
/// reach: whether the client is still there, and what it cost.
pub(super) fn start_bash(
    client: &mut Client,
    world: &mut ServerWorld,
    target: Option<Id>,
) -> (bool, u32) {
    let Some(swing) = client.fighter().bash() else {
        debug!("Not starting Bash: no shield held");
        return (true, 0);
    };
    let reached = target.filter(|&id| {
        let at = client.mob_in_sight(world, id);
        at.is_some_and(|at| client.reaches(world, &at, &swing))
    });
    let Some(target) = reached else {
        debug!("Not starting Bash: nothing in reach");
        return (true, 0);
    };
    let tick = world.action_clock.ticks();
    let lands_in = ticks_for(swing.wind_up, client.speed);
    client.fight.pending = Some(Pending {
        target,
        act: Act::Bash(swing),
        lands_at: tick + lands_in,
    });
    let limits = client.limits(tick);
    client.sheet.vitals.in_combat(limits, tick);
    client.send_vitals(tick);
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: shared::ability::Ability::Bash,
        target: Some(target),
        lands_in: lands_in as u32,
        ready_in: ticks_for(swing.cost, client.speed) as u32,
    });
    (stayed, swing.cost)
}

/// A bash lands on `target` if it is still in sight and reach: harmed and
/// put back, practising the Unarmed skill.
pub(super) fn land_bash(
    client: &mut Client,
    world: &mut ServerWorld,
    target: Id,
    swing: Swing,
) -> bool {
    let tick = world.action_clock.ticks();
    let at = client.mob_in_sight(world, target);
    let reached = at.filter(|at| client.reaches(world, at, &swing));
    let (Some(_), Some(visit)) = (reached, client.visit.as_ref()) else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(target),
            landed: Landed::Fizzled,
        });
    };
    let place = (visit.population(), visit.index());
    let striker = Striker {
        id: client.entity_id(),
        position: visit.position(),
        fighter: client.fighter(),
        swing,
        with: StrikeWith::Bash,
        body: client.body(world),
    };
    let skill = swing.weapon.attack_skill(striker.fighter.kind);
    let Some(hit) = hit_mob(world, place, target, striker, tick) else {
        return true;
    };
    stagger_mob(world, place.0, target, BASH_STAGGER, tick);
    client.practise(skill, hit.kind, tick);
    // The shield wears by what it met, as a weapon (durability plan PR 3).
    let shield = client.inventory.held_shield().map(|held| held.id);
    if shield.is_some_and(|shield| client.inventory.wear_striker(shield, &hit.met)) {
        client.send_inventory();
    }
    client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(target),
            landed: Landed::Hit {
                harm: hit.harm,
                left: hit.left,
                struck: hit.struck,
            },
        })
}
