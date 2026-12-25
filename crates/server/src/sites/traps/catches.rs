//! Who a trap going off catches (traps plan PR 4), and its hit on each: on
//! the ground or a wall, everyone in its cell (players only if it catches
//! them: a site's own trap), on a door or chest whoever opened it; a net, a
//! cloud or an explosion everyone within its area round its cell (PR 8), mobs
//! in the wilderness a site is set into too (`mobs_on.rs`). Gone off as one
//! player's message is answered, it catches the other players in the same
//! tick (`catch_others`). A
//! coating is used up once it gets into someone; a hold is kept, to struggle
//! (or climb) out of, but a deadfall's knockdown simply passes. A trapdoor
//! drops the players it catches to the level below (`sites::fall_through`). An arrow
//! trap catches no one itself: it shoots (`shots.rs`).

use shared::id::Id;
use shared::ranged::Tangle;
use shared::trap::{HOLD_STEP_MS, Mount, SetTrap, Setter, TrapPiece, in_area};

use shared::ranged::ms_ticks;

use super::mobs_on::mobs_on;
use super::{Hold, Reaching, TrapNow, TrapPlace, Victim, hit_of, trap_mut};
use crate::ServerWorld;
use crate::connections::{Client, trapped};
use crate::entities::{Harmer, trapped as mobs};

/// Who a trap has caught, still to be seen to.
#[derive(Default)]
struct Caught {
    /// Its coating got into someone.
    poisoned: bool,
    /// Those it holds, each with the cell they are held in.
    held: Vec<(Victim, (i32, i32))>,
}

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
    if device.sprung().shoots {
        let shot = super::shots::shoot(world, clients, (place, trap), victim, now);
        if !shot && let Some(kept) = trap_mut(world, place, trap.id) {
            // Nowhere to shoot: its arrows are still in it.
            (kept.arrows, kept.spent) = (trap.arrows, trap.spent);
            kept.loaded.clone_from(&trap.loaded);
        }
        return;
    }
    let mut caught = Caught::default();
    let dropped = catch_players(world, clients, (place, trap, victim, &[]), now, &mut caught);
    catch_mobs(world, (place, trap, victim), now, &mut caught);
    see_to(world, clients, (place, trap), (caught, dropped), now);
}

/// A trap that went off for one player alone reaches the other players there,
/// in the same tick. Mobs were caught as it went off.
pub(super) fn catch_others(
    world: &mut ServerWorld,
    clients: &mut [Client],
    one: &Reaching,
    now: TrapNow,
) {
    let (place, trap) = (one.place, &one.trap);
    let mut caught = Caught::default();
    let going_off = (place, trap, one.victim, one.met.as_slice());
    let dropped = catch_players(world, clients, going_off, now, &mut caught);
    see_to(world, clients, (place, trap), (caught, dropped), now);
}

/// Whether `trap`, set off by `victim`, reaches `me` standing in cell `at`.
fn reaches(trap: &SetTrap, victim: Victim, (at, me): ((i32, i32), Victim)) -> bool {
    let TrapPiece::Device(device) = trap.piece else {
        return false;
    };
    match (device.sprung().area, trap.at.mount()) {
        (0, Mount::Ground | Mount::Wall) => at == trap.at.cell(),
        (0, Mount::Door | Mount::Chest) => victim == me,
        (area, _) => in_area(trap.at.cell(), area, at),
    }
}

/// Catches the players on its place it reaches but those `met` already:
/// which of `clients` fall through it.
fn catch_players(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, trap, victim, met): (TrapPlace, &SetTrap, Victim, &[Id]),
    now: TrapNow,
    caught: &mut Caught,
) -> Vec<usize> {
    let drops = matches!(trap.piece, TrapPiece::Device(device) if device.sprung().drops);
    let mut dropped = Vec::new();
    for (index, client) in clients.iter_mut().enumerate() {
        let me = Victim::Player(client.entity_id());
        let here = (client.visit.as_ref()).and_then(|visit| visit.trap_here());
        let Some(at) = here.filter(|(on, _)| *on == place).map(|(_, at)| at) else {
            continue;
        };
        let by_site = trap.catches_players() || victim == me && trap.at.mount().is_opened();
        let tried = met.contains(&client.entity_id());
        if tried || !reaches(trap, victim, (at, me)) || !by_site || client.is_gone() {
            continue;
        }
        let hit = hit_of(trap, &trapped::trap_body(client, now.tick), now);
        caught.poisoned |= hit.poisoned;
        if trapped::trap_player(client, world, (&hit, trap.id), now.tick) {
            if hit.hold.is_some() {
                caught.held.push((me, at));
            }
            if drops {
                dropped.push(index);
            }
        }
    }
    dropped
}

/// Catches the mobs on its place it reaches.
fn catch_mobs(
    world: &mut ServerWorld,
    (place, trap, victim): (TrapPlace, &SetTrap, Victim),
    now: TrapNow,
    caught: &mut Caught,
) {
    for one in mobs_on(world, place) {
        let (population, mob) = (one.population, one.mob.id);
        let me = Victim::Mob {
            place: population,
            id: mob,
        };
        let Some(body) = reaches(trap, victim, (one.at, me))
            .then(|| mobs::trap_mob_body(world, population, mob))
            .flatten()
        else {
            continue;
        };
        let hit = hit_of(trap, &body, now);
        caught.poisoned |= hit.poisoned;
        let by = Harmer {
            id: harmer_id(trap),
            position: one.here(trap.at.cell()),
            kind: one.mob.kind,
            member: None,
            struck: None,
            critical: false,
            how: shared::combat::HarmKind::Blow,
        };
        let stays = mobs::trap_mob(world, (population, one.index), mob, &hit, by, now.tick);
        if stays && hit.hold.is_some() {
            // By its own level's cells, as it is looked for (`holds.rs`).
            let (x, y) = one.mob.cell;
            if let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) {
                caught.held.push((me, (x, y)));
            }
        }
    }
}

/// What follows for those `caught`: the ones over a trapdoor fall, a coating
/// that got into someone is used up, and holds are kept.
fn see_to(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, trap): (TrapPlace, &SetTrap),
    (caught, dropped): (Caught, Vec<usize>),
    now: TrapNow,
) {
    let TrapPiece::Device(device) = trap.piece else {
        return;
    };
    for index in dropped {
        crate::sites::fall_through(&mut clients[index], world);
    }
    if caught.poisoned
        && let Some(kept) = trap_mut(world, place, trap.id)
    {
        kept.coating = None;
    }
    let holds = device.sprung().holds;
    let Some(tangle) = holds.filter(|&tangle| tangle != Tangle::Tripped) else {
        return;
    };
    for (victim, cell) in caught.held {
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
