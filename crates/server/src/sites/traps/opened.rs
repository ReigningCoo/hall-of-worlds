//! Traps on doors and chests (traps plan PR 4): set off by a player opening
//! or unlocking the door (`sites::open_door`), or taking from or putting into
//! the chest (`connections::bench`), catching only them. Mobs opening doors
//! set none off yet: on a level with traps, its own creatures know them.

use shared::trap::{Cause, Mount};

use super::{TrapNow, Victim, is_ready, set_off, traps_on};
use crate::ServerWorld;
use crate::connections::Client;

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
