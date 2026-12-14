//! Who a trap going off catches (traps plan PR 4), and its hit on each: on
//! the ground or a wall, everyone in its cell (players only if it catches
//! them: a site's own trap), on a door or chest whoever opened it. A coating
//! is used up once it gets into someone; a hold is kept, to struggle out of.

use shared::id::Id;
use shared::trap::{HOLD_STEP_MS, Mount, SetTrap, Setter, TrapPiece};

use shared::ranged::ms_ticks;

use super::{Hold, TrapNow, TrapPlace, Victim, hit_of, trap_mut};
use crate::ServerWorld;
use crate::connections::{Client, trapped};
use crate::entities::{Harmer, trapped as mobs};

/// `trap`, kept on `place`, has gone off at `now`, set off by `victim`.
pub(super) fn catch(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, trap): (TrapPlace, &SetTrap),
    victim: Victim,
    now: TrapNow,
) {
    let TrapPiece::Device(device) = trap.piece else {
        return;
    };
    let in_cell = matches!(trap.at.mount(), Mount::Ground | Mount::Wall);
    let cell = trap.at.cell();
    let mut poisoned = false;
    let mut held = Vec::new();
    for client in clients.iter_mut() {
        let me = Victim::Player(client.entity_id());
        let here = (client.visit.as_ref()).and_then(|visit| visit.trap_here());
        let caught = match in_cell {
            true => trap.catches_players() && here == Some((place, cell)),
            false => victim == me,
        };
        if !caught || client.is_gone() {
            continue;
        }
        let hit = hit_of(trap, &trapped::trap_body(client, now.tick), now);
        poisoned |= hit.poisoned;
        if trapped::trap_player(client, world, (&hit, trap.id), now.tick) && hit.hold.is_some() {
            held.push(me);
        }
    }
    let population = (place.site, place.index);
    for mob in mobs::mobs_for_traps(world, population) {
        let me = Victim::Mob {
            place: population,
            id: mob.id,
        };
        let (x, y) = (i64::from(cell.0), i64::from(cell.1));
        let caught = match in_cell {
            true => mob.cell == (x, y),
            false => victim == me,
        };
        let Some(body) = caught
            .then(|| mobs::trap_mob_body(world, population, mob.id))
            .flatten()
        else {
            continue;
        };
        let hit = hit_of(trap, &body, now);
        poisoned |= hit.poisoned;
        let by = Harmer {
            id: harmer_id(trap),
            position: (x, y),
            kind: mob.kind,
            member: None,
            struck: None,
            critical: false,
            how: shared::combat::HarmKind::Blow,
        };
        let stays = mobs::trap_mob(world, (population, place.index), mob.id, &hit, by, now.tick);
        if stays && hit.hold.is_some() {
            held.push(me);
        }
    }
    if poisoned && let Some(kept) = trap_mut(world, place, trap.id) {
        kept.coating = None;
    }
    let Some(tangle) = device.sprung().holds else {
        return;
    };
    for victim in held {
        world.traps.holds.retain(|hold| hold.victim != victim);
        world.traps.holds.push(Hold {
            victim,
            place,
            cell,
            trap: trap.id,
            device,
            quality: trap.quality,
            tangle,
            next: now.tick + ms_ticks(HOLD_STEP_MS),
        });
    }
}

/// Who a mob is harmed by: whoever set the trap, else the trap itself.
fn harmer_id(trap: &SetTrap) -> Id {
    match trap.setter {
        Setter::Character(id) => id,
        Setter::Site => trap.id,
    }
}
