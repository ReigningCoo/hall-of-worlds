//! Fire and flaming traps (traps plan PR 8): fire reaching a cell (a Fire
//! spell landing, a burning arrow falling, a flaming trap burning beside it)
//! sets off the flaming traps there (`Cause::Fire`), which explode over
//! their area (their hit, `catches.rs`), burn on for `BURN_SECONDS` harming
//! whoever is there each second, and reach the oil beside them a moment later
//! (`SPREAD_MS`).

use shared::combat::HarmKind;
use shared::trap::{BURN_HARM, BURN_SECONDS, Cause, SPREAD_MS, SetTrap, area_cells};
use shared::vitals::Points;

use super::catches::harmer_id;
use super::{Burning, Kindled, TrapHit, TrapNow, TrapPlace, Victim, is_ready, set_off, traps_on};
use crate::ServerWorld;
use crate::connections::{Client, trapped};
use crate::entities::{Harmer, trapped as mobs};

/// A second between burning's harms, in milliseconds.
const BURN_STEP_MS: u64 = 1_000;

/// Fire reaches `cell` on `place` once the server's clock reaches `due_ms`.
pub(crate) fn kindle(world: &mut ServerWorld, place: TrapPlace, cell: (i32, i32), due_ms: u64) {
    let kindled = Kindled {
        place,
        cell,
        due_ms,
    };
    if !world.traps.kindled.contains(&kindled) {
        world.traps.kindled.push(kindled);
    }
}

/// `trap`, a flaming trap on `place` reaching `area` cells round its own,
/// has gone off at `now`: it burns on, and fire reaches the cells round it.
pub(super) fn burn(
    world: &mut ServerWorld,
    (place, trap): (TrapPlace, &SetTrap),
    area: u8,
    now: TrapNow,
) {
    let cell = trap.at.cell();
    world.traps.burning.push(Burning {
        place,
        trap: trap.clone(),
        cells: area_cells(cell, area),
        until_ms: now.ms + u64::from(BURN_SECONDS) * 1000,
        next_ms: now.ms + BURN_STEP_MS,
    });
    for beside in area_cells(cell, area + 1) {
        if beside != cell {
            kindle(world, place, beside, now.ms + SPREAD_MS);
        }
    }
}

/// Every tick: fire due reaches its cells, and what burns harms.
pub(super) fn run_fire(world: &mut ServerWorld, clients: &mut [Client], now: TrapNow) {
    let (due, later) = std::mem::take(&mut world.traps.kindled)
        .into_iter()
        .partition::<Vec<_>, _>(|kindled| kindled.due_ms <= now.ms);
    world.traps.kindled = later;
    for kindled in due {
        let lit: Vec<SetTrap> = (traps_on(world, kindled.place).iter())
            .filter(|trap| trap.at.cell() == kindled.cell)
            .cloned()
            .collect();
        for trap in lit {
            if trap.sets_off(Cause::Fire, is_ready(world, &trap, now)) {
                set_off(
                    world,
                    clients,
                    (kindled.place, trap.id),
                    Victim::Nobody,
                    now,
                );
            }
        }
    }
    let burning = std::mem::take(&mut world.traps.burning);
    for mut fire in burning {
        if fire.next_ms <= now.ms {
            scorch(world, clients, &fire, now);
            fire.next_ms += BURN_STEP_MS;
        }
        if fire.until_ms > now.ms {
            world.traps.burning.push(fire);
        }
    }
}

/// A second of `fire` harming everyone in its cells: fire, past armour.
fn scorch(world: &mut ServerWorld, clients: &mut [Client], fire: &Burning, now: TrapNow) {
    let hit = TrapHit {
        harm: Points(BURN_HARM),
        ..TrapHit::default()
    };
    let place = fire.place;
    for client in clients.iter_mut() {
        let here = (client.visit.as_ref()).and_then(|visit| visit.trap_here());
        let caught = here.is_some_and(|(on, at)| on == place && fire.cells.contains(&at));
        if caught && fire.trap.catches_players() && !client.is_gone() {
            trapped::trap_player(client, world, (&hit, fire.trap.id), now.tick);
        }
    }
    let population = (place.site, place.index);
    for mob in mobs::mobs_for_traps(world, population) {
        let at = (i32::try_from(mob.cell.0), i32::try_from(mob.cell.1));
        let (Ok(x), Ok(y)) = at else {
            continue;
        };
        if !fire.cells.contains(&(x, y)) {
            continue;
        }
        let by = Harmer {
            id: harmer_id(&fire.trap),
            position: mob.cell,
            kind: mob.kind,
            member: None,
            struck: None,
            critical: false,
            how: HarmKind::Blow,
        };
        mobs::trap_mob(world, (population, place.index), mob.id, &hit, by, now.tick);
    }
}
