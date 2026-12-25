//! A player taming a wild animal (`Ability::Tame`, companions plan PR 8,
//! `shared::companion::tame`): food it eats offered to it while it is in
//! sight and within an unarmed reach, and after a few seconds the check.
//! Tamed, it becomes their pet where it stands (`entities::companion`'s
//! `tamed.rs`, `companions::give`); else it eats and stays, runs, or turns
//! on them. Each try uses a food and practises Taming.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::companion::tame::{TAME_SECONDS, TAMING, TameCheck, Taming, Untameable};
use shared::companion::tame::{food_for, is_predator, tameable};
use shared::companion::{CompanionKind, CompanionNews, Stance};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::{CharacterId, Landed, ServerMessage};
use shared::skill::{SkillId, VALUE_SCALE};

use super::Client;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::companions::{Rolled, give};
use crate::entities::companion::{Tie, Wild};

/// Practice a try gives Taming.
const TAME_PRACTICE: u32 = 20;

/// Begins offering food to `target` if it is an animal in sight and reach
/// that might be tamed, and something it eats is carried; `size` is the most
/// in a group. Whether the client is still there, and what it cost.
pub(crate) fn start_tame(
    client: &mut Client,
    world: &mut ServerWorld,
    target: Option<Id>,
    size: u8,
) -> (bool, u32) {
    if client.fight.pending.is_some() || !Ability::Tame.can_use(&client.inventory, &client.sheet) {
        return (true, 0);
    }
    let Some((target, at)) = target.and_then(|id| Some((id, client.mob_in_sight(world, id)?)))
    else {
        debug!("Not starting Tame: nothing in sight");
        return (true, 0);
    };
    let swing = client.fighter().kick();
    if !client.reaches(world, &at, &swing) {
        debug!("Not starting Tame: out of reach");
        return (true, 0);
    }
    client.face_spot(at.at);
    let Some(wild) = wild(client, world, target) else {
        return (true, 0);
    };
    let refused = match tameable(wild.kind) {
        Err(why) => Some(Taming::Untameable(why)),
        Ok(()) if wild.void => Some(Taming::Untameable(Untameable::TooWild)),
        Ok(()) if wild.owned => Some(Taming::Untameable(Untameable::Owned)),
        Ok(()) if food_for(&client.inventory, wild.kind).is_none() => Some(Taming::NoFood),
        Ok(()) => None,
    };
    if let Some(taming) = refused {
        return (landed(client, target, taming), 0);
    }
    if !crate::companions::pets_fit(client, world, 1, size) {
        let why = shared::companion::CompanionRefusal::NoPetBed;
        let news = CompanionNews::Refused(why);
        return (client.link.send(&ServerMessage::Companion(news)), 0);
    }
    let tick = world.action_clock.ticks();
    let lands_in = TAME_SECONDS * ACTION_TICKS_PER_SECOND as u64;
    client.fight.pending = Some(Pending {
        target,
        act: Act::Tame(size),
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Tame,
        target: Some(target),
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    (stayed, 0)
}

/// The food offered: if `target` is still in reach and calm, one food is
/// taken and the check made. Whether the client is still there.
pub(crate) fn land_tame(
    client: &mut Client,
    world: &mut ServerWorld,
    target: Id,
    size: u8,
) -> bool {
    let at = client.mob_in_sight(world, target);
    let swing = client.fighter().kick();
    let reached = at.is_some_and(|at| client.reaches(world, &at, &swing));
    let (true, Some(wild)) = (reached, wild(client, world, target)) else {
        return landed_as(client, target, Landed::Fizzled);
    };
    // Someone else's offer may have landed first.
    if wild.owned {
        return landed(client, target, Taming::Untameable(Untameable::Owned));
    }
    if !wild.calm {
        return landed(client, target, Taming::NotCalm);
    }
    let Some(food) = food_for(&client.inventory, wild.kind) else {
        return landed(client, target, Taming::NoFood);
    };
    client.inventory.take_one(food, &mut crate::ids::new_id);
    let tick = world.action_clock.ticks();
    let check = TameCheck {
        taming: SkillId::find(TAMING).map_or(0, |id| client.sheet.skills.total(id) / VALUE_SCALE),
        empathy: client.bonused.attributes.empathy,
        will: wild.will,
        temper: wild.temper,
        stage: wild.stage,
        predator: is_predator(wild.kind),
    };
    let roll = target.seed().derive("tame").at(&[tick as i64]);
    let mut taming = check.outcome(roll);
    practise_animals(client, TAMING, TAME_PRACTICE, tick);
    let place = client.visit.as_ref().map(|visit| visit.population());
    match (taming, place) {
        (Taming::Tamed, Some(place)) => {
            if !tamed(client, world, (place, target), (wild, size)) {
                taming = Taming::Unmoved;
            }
        }
        (Taming::Scared | Taming::Angered, Some(place)) => {
            let angered = taming == Taming::Angered;
            world.tame_failed(place, target, client.entity_id(), angered);
        }
        _ => {}
    }
    client.send_inventory() && client.send_sheet(tick) && landed(client, target, taming)
}

/// Makes `target` the client's pet, named for now from its id (theirs to
/// change, as a pet bought): whether it could be.
fn tamed(
    client: &mut Client,
    world: &mut ServerWorld,
    (place, target): ((crate::storage::SiteId, u32), Id),
    (wild, size): (Wild, u8),
) -> bool {
    let name = shared::story::animal_name(target.seed().derive("tamed"));
    let rolled = Rolled {
        creature: wild.kind,
        seed: target.seed(),
        already: Some((target, wild.gender, wild.appearance)),
        quality: shared::item::Quality::Common,
    };
    let given = give(
        client,
        world,
        (rolled, CompanionKind::Pet, name.clone()),
        Some(size),
    );
    if given.is_err() {
        return false;
    }
    let mut tie = Tie::new(client.entity_id(), CompanionKind::Pet, name, Stance::Follow);
    // Named for its owner at once, not only by the next tick's orders: the
    // look sent as it turns friendly would otherwise name no one.
    tie.owner_name = client.name.clone();
    world.tame_in_place(place, target, tie);
    bevy::log::info!("{} tamed {target:?}", client.in_log());
    true
}

/// What the client's tamer finds of mob `target` on their level.
fn wild(client: &Client, world: &ServerWorld, target: Id) -> Option<Wild> {
    let visit = client.visit.as_ref()?;
    let place = visit.population();
    let character = client
        .character_id
        .unwrap_or(CharacterId(client.entity_id()));
    world.wild_animal(place, target, (client.inventory.creature, character))
}

/// Tells the client what came of it.
fn landed(client: &mut Client, target: Id, taming: Taming) -> bool {
    landed_as(client, target, Landed::Tamed(taming))
}

fn landed_as(client: &mut Client, target: Id, landed: Landed) -> bool {
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: Some(target),
        landed,
    })
}

/// Practises the skill at `path` (Taming, or Training: companions plan PR 9)
/// by `amount`, through the 5-second windows all practice goes by.
pub(crate) fn practise_animals(client: &mut Client, path: &str, amount: u32, tick: u64) {
    if let Some(skill) = SkillId::find(path) {
        let amount = client.learning.skills.take(skill, amount, tick);
        client.sheet.skills.practise(skill, amount);
        client.sheet.skills.used(skill, client.activity.played);
    }
    client.unsaved = true;
}
