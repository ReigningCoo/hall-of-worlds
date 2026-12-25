//! Traps set off by stepping (traps plan PR 4): a player's move into a
//! trap's cell, as soon as it is taken, and mobs' moves seen each tick
//! (`run.rs`). Those who know a snare or alarm is there pass it (a player's
//! knowledge: `known.rs`, its companions' too); a level's own creatures pass its snares and
//! alarms, work the safeties they can (`denizens.rs`), and keep off the rest,
//! set off only if driven in.

use shared::trap::{Cause, Mount, Passer, Setter};

use super::denizens::work_as_denizen;
use super::{TrapNow, TrapPlace, Victim, is_ready, set_off, traps_on};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::trapped::TrapMob;

/// After `client`'s move: the traps in the cell they came into go off, if
/// they set them off.
pub(crate) fn stepped(client: &mut Client, world: &mut ServerWorld) {
    came_into(std::slice::from_mut(client), 0, world);
}

/// `stepped` for `clients[index]`, knocked into the cell they are in: the
/// traps catch whoever else of `clients` is there too.
pub(crate) fn came_into(clients: &mut [Client], index: usize, world: &mut ServerWorld) {
    let client = &clients[index];
    let Some((place, cell)) = client.visit.as_ref().and_then(|visit| visit.trap_here()) else {
        return;
    };
    let now = TrapNow::of(world);
    let grams = client.inventory.weight_with_creature();
    let levitating = client.sheet.levitating();
    for trap in stepped_on(world, place, cell) {
        let client = &clients[index];
        let passer = Passer {
            grams,
            levitating,
            knows: client.knows_trap(place, &trap),
            player: true,
        };
        if trap.sets_off(Cause::Enters(passer), is_ready(world, &trap, now)) {
            let me = Victim::Player(client.entity_id());
            set_off(world, clients, (place, trap.id), me, now);
        }
    }
}

/// After `mob` came into its cell on `place`: the traps there it sets off go
/// off, catching whoever is in `clients` there too.
pub(super) fn mob_stepped(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, mob): (TrapPlace, TrapMob),
    now: TrapNow,
) {
    let (Ok(x), Ok(y)) = (i32::try_from(mob.cell.0), i32::try_from(mob.cell.1)) else {
        return;
    };
    let cell = (x, y);
    // A companion knows the traps its owner does.
    let owner = (mob.owner).and_then(|owner| clients.iter().find(|one| one.entity_id() == owner));
    let known: Vec<_> = stepped_on(world, place, cell)
        .into_iter()
        .map(|trap| {
            (
                owner.is_some_and(|owner| owner.knows_trap(place, &trap)),
                trap,
            )
        })
        .collect();
    for (with_owner, trap) in known {
        let own = mob.denizen && trap.setter == Setter::Site;
        if own && work_as_denizen(world, (place, mob.id), &trap, now) {
            continue;
        }
        let passer = Passer {
            grams: mob.grams,
            levitating: mob.levitating,
            knows: own || with_owner,
            player: false,
        };
        if trap.sets_off(Cause::Enters(passer), is_ready(world, &trap, now)) {
            let me = Victim::Mob {
                place: (place.site, place.index),
                id: mob.id,
            };
            set_off(world, clients, (place, trap.id), me, now);
        }
    }
}

/// The traps on the ground or set off from in front of a wall in `cell`.
pub(super) fn stepped_on(
    world: &mut ServerWorld,
    place: TrapPlace,
    cell: (i32, i32),
) -> Vec<shared::trap::SetTrap> {
    (traps_on(world, place).iter())
        .filter(|trap| trap.at.cell() == cell)
        .filter(|trap| matches!(trap.at.mount(), Mount::Ground | Mount::Wall))
        .cloned()
        .collect()
}
