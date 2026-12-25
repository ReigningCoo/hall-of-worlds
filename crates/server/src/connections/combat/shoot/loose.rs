//! A shot's wind-up over: it leaves. Turned to the target if it is still in
//! sight (else the way they face), off by the spread, the ammunition or the
//! thing thrown taken out of the inventory, and flying from the next tick.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::protocol::{Landed, ServerMessage, ShotId};
use shared::ranged::{Flight, Loosed, ammo_to_use, deviate, loose, spread};
use shared::rng::Seed;
use shared::wear::Remover;

use super::{InFlight, Way};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;

/// What a shot needs before it leaves: how it leaves, its spread, and the
/// ammunition stack it comes from (`None`: the held thing thrown itself).
struct Ready {
    loosed: Loosed,
    spread: u64,
    stack: Option<Id>,
    held: Id,
}

/// The shot the player could loose now with what they hold and carry.
fn ready(client: &Client) -> Option<Ready> {
    let held = client.inventory.held_launcher()?;
    let stack = match held.ranged().filter(|_| held.shoots()) {
        Some(form) => Some(ammo_to_use(&client.inventory, form)?.0),
        None => None,
    };
    let ammo = stack.and_then(|stack| client.inventory.find(stack)?.top().ammo());
    if stack.is_none() && !client.inventory.may_remove(held.item.id, Remover::Wearer) {
        // A cursed weapon won't leave the hand.
        return None;
    }
    let attributes = &client.bonused.attributes;
    let loosed = loose(&held, ammo, attributes.strength)?;
    let accuracy = ammo.map_or(100, |ammo| ammo.accuracy_percent());
    let skill = client.skill_now(held.skill());
    Some(Ready {
        loosed,
        spread: spread(&held, skill, attributes.perception, accuracy),
        stack,
        held: held.item.id,
    })
}

/// Whether there is something to shoot or throw now (Ranged Attack's check
/// as it begins).
pub(super) fn can_loose(client: &Client) -> bool {
    ready(client).is_some()
}

/// The wind-up is over: it leaves aimed at `target` (the player's own id: the
/// way they face), or fizzles if there is nothing to shoot any more, or not
/// `with` what it was begun with.
/// Whether the client stays.
pub(in crate::connections) fn land_shot(
    client: &mut Client,
    world: &mut ServerWorld,
    target: Id,
    with: Id,
) -> bool {
    let tick = world.action_clock.ticks();
    let me = client.entity_id();
    if target != me
        && let Some(at) = client.mob_in_sight(world, target)
        && !client.face_spot(at.at)
    {
        return false;
    }
    let shown_target = (target != me).then_some(target);
    let ready = ready(client).filter(|ready| ready.held == with);
    let (Some(ready), Some(body), Some(visit)) = (ready, client.body(world), client.visit.as_ref())
    else {
        debug!("A shot fizzled: nothing to shoot, or off levels");
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: shown_target,
            landed: Landed::Fizzled,
        });
    };
    let (place, here, ground) = (visit.population(), visit.index(), visit.ground_site());
    let (a, b) = me.0.as_u64_pair();
    let mut rng = Seed::new(Seed::new(tick).derive("shot").at(&[a as i64, b as i64])).rng();
    let heading = deviate(client.heading, ready.spread, &mut rng);
    let flight = Flight::new(
        visit.cells(),
        (body.at, body.height),
        heading,
        &ready.loosed.launch,
        ready.loosed.cap,
    );
    let item = match ready.stack {
        Some(stack) => client.inventory.take_one(stack, &mut new_id),
        None => take_thrown(&mut client.inventory, ready.held),
    };
    let Some(item) = item else {
        return true;
    };
    let id = ShotId {
        shooter: me,
        number: client.shooting.shots,
    };
    client.shooting.shots = client.shooting.shots.wrapping_add(1);
    client.shooting.flying.push(InFlight {
        id,
        flight,
        item,
        shot: ready.loosed.shot,
        world: client.world,
        place,
        here,
        ground,
        launched: tick,
        along: 0,
        told: false,
        watching: Vec::new(),
        way: Way::Out,
    });
    crate::entities::make_noise(world, place, shared::noise::Source::Shot, body.at);
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: shown_target,
            landed: Landed::Loosed,
        })
}

/// One of the held stack (a dart off a handful), or the held thing itself;
/// else one from a shield's hollow (shields plan PR 4: `held_launcher`).
fn take_thrown(inventory: &mut Inventory, held: Id) -> Option<Item> {
    let Some(worn) = inventory.worn.iter_mut().find(|item| item.id == held) else {
        return inventory.take_one(held, &mut new_id);
    };
    match worn.take_top(&mut new_id) {
        Some(one) => Some(one),
        None => inventory.hand_over(held),
    }
}
