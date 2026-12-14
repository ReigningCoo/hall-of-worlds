//! Who a trap going off catches (traps plan PR 4), and its hit on each: on
//! the ground or a wall, everyone in its cell (players only if it catches
//! them: a site's own trap), on a door or chest whoever opened it; a net, a
//! cloud or an explosion everyone within its area round its cell (PR 8). A
//! coating is used up once it gets into someone; a hold is kept, to struggle
//! (or climb) out of, but a deadfall's knockdown simply passes. A trapdoor
//! drops the players it catches to the level below (`sites::fall_through`). An arrow
//! trap catches no one itself: it shoots (`shots.rs`).

use shared::id::Id;
use shared::ranged::Tangle;
use shared::trap::{HOLD_STEP_MS, Mount, SetTrap, Setter, TrapPiece, in_area};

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
    let sprung = device.sprung();
    if sprung.shoots {
        super::shots::shoot(world, clients, (place, trap), victim, now);
        return;
    }
    let cell = trap.at.cell();
    let catches = |at: (i32, i32), me: Victim| match (sprung.area, trap.at.mount()) {
        (0, Mount::Ground | Mount::Wall) => at == cell,
        (0, Mount::Door | Mount::Chest) => victim == me,
        (area, _) => in_area(cell, area, at),
    };
    let mut poisoned = false;
    let mut held = Vec::new();
    let mut dropped = Vec::new();
    for (index, client) in clients.iter_mut().enumerate() {
        let me = Victim::Player(client.entity_id());
        let here = (client.visit.as_ref()).and_then(|visit| visit.trap_here());
        let Some(at) = here.filter(|(on, _)| *on == place).map(|(_, at)| at) else {
            continue;
        };
        let by_site = trap.catches_players() || victim == me && trap.at.mount().is_opened();
        if !catches(at, me) || !by_site || client.is_gone() {
            continue;
        }
        let hit = hit_of(trap, &trapped::trap_body(client, now.tick), now);
        poisoned |= hit.poisoned;
        if trapped::trap_player(client, world, (&hit, trap.id), now.tick) {
            if hit.hold.is_some() {
                held.push((me, at));
            }
            if sprung.drops {
                dropped.push(index);
            }
        }
    }
    let population = (place.site, place.index);
    for mob in mobs::mobs_for_traps(world, population) {
        let me = Victim::Mob {
            place: population,
            id: mob.id,
        };
        let at = (i32::try_from(mob.cell.0), i32::try_from(mob.cell.1));
        let (Ok(x), Ok(y)) = at else {
            continue;
        };
        let Some(body) = catches((x, y), me)
            .then(|| mobs::trap_mob_body(world, population, mob.id))
            .flatten()
        else {
            continue;
        };
        let hit = hit_of(trap, &body, now);
        poisoned |= hit.poisoned;
        let (cx, cy) = (i64::from(cell.0), i64::from(cell.1));
        let by = Harmer {
            id: harmer_id(trap),
            position: (cx, cy),
            kind: mob.kind,
            member: None,
            struck: None,
            critical: false,
            how: shared::combat::HarmKind::Blow,
        };
        let stays = mobs::trap_mob(world, (population, place.index), mob.id, &hit, by, now.tick);
        if stays && hit.hold.is_some() {
            held.push((me, (x, y)));
        }
    }
    for index in dropped {
        crate::sites::fall_through(&mut clients[index], world);
    }
    if poisoned && let Some(kept) = trap_mut(world, place, trap.id) {
        kept.coating = None;
    }
    let Some(tangle) = sprung.holds.filter(|&tangle| tangle != Tangle::Tripped) else {
        return;
    };
    for (victim, cell) in held {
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
pub(super) fn harmer_id(trap: &SetTrap) -> Id {
    match trap.setter {
        Setter::Character(id) => id,
        Setter::Site => trap.id,
    }
}
