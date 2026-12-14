//! Traps on doors and chests (traps plan PR 4): set off by a player opening
//! or unlocking the door (`sites::open_door`), or taking from or putting into
//! the chest (`connections::bench`), catching only them; or by a mob that
//! isn't one of the level's denizens opening a door (`opened_by_mob`, traps
//! plan PR 9). Denizens know their doors' traps.

use shared::id::Id;
use shared::trap::{Cause, Mount};

use super::{TrapNow, TrapPlace, Victim, is_ready, set_off, traps_on};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// `client` has opened the door, or the chest, at the visit's cell `at`
/// (`mount`): its traps go off. Whether they are still on the level.
pub(crate) fn opened(
    client: &mut Client,
    world: &mut ServerWorld,
    at: (i64, i64),
    mount: Mount,
) -> bool {
    let Some((place, cell)) = client.visit.as_ref().and_then(|visit| visit.trap_cell(at)) else {
        return client.visit.is_some();
    };
    let now = TrapNow::of(world);
    let traps: Vec<_> = (traps_on(world, place).iter())
        .filter(|trap| trap.at.cell() == cell && trap.at.mount() == mount)
        .cloned()
        .collect();
    for trap in traps {
        let ready = is_ready(world, &trap, now);
        if trap.sets_off(Cause::Opens { player: true }, ready) {
            let me = Victim::Player(client.entity_id());
            set_off(
                world,
                std::slice::from_mut(client),
                (place, trap.id),
                me,
                now,
            );
        }
    }
    client.visit.is_some()
}

/// Mob `mob`, a stranger to the site level `place`, has opened its door at
/// `at`: the door's traps go off, catching it (and those in their area).
pub(crate) fn opened_by_mob(
    world: &mut ServerWorld,
    clients: &mut [Client],
    ((site, index), at, mob): ((SiteId, u32), (i64, i64), Id),
) {
    let (Ok(x), Ok(y)) = (i32::try_from(at.0), i32::try_from(at.1)) else {
        return;
    };
    let place = TrapPlace { site, index };
    let now = TrapNow::of(world);
    let traps: Vec<_> = (traps_on(world, place).iter())
        .filter(|trap| trap.at.cell() == (x, y) && trap.at.mount() == Mount::Door)
        .cloned()
        .collect();
    for trap in traps {
        let ready = is_ready(world, &trap, now);
        if trap.sets_off(Cause::Opens { player: false }, ready) {
            let me = Victim::Mob {
                place: (site, index),
                id: mob,
            };
            set_off(world, clients, (place, trap.id), me, now);
        }
    }
}
