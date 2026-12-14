//! The held struggling (traps plan PR 4): once a second each creature a
//! snare, jaw trap or net holds tries to break free, and one in a pit to
//! climb out (`shared::trap::gets_free`, by Strength and Agility against the
//! trap's quality, a pit's by Climbing too); held another second if not. One
//! who has left its cell (moved, killed, gone) is out of it.

use shared::trap::{HOLD_STEP_MS, gets_free, held, roll};

use shared::ranged::ms_ticks;

use super::{Hold, TrapNow, Victim};
use crate::ServerWorld;
use crate::connections::{Client, trapped};
use crate::entities::{entangle_mob, held_mob, trapped as mobs};

/// Every tick: the holds whose second is up struggle.
pub(crate) fn struggle(world: &mut ServerWorld, clients: &mut [Client], now: TrapNow) {
    let (due, later) = std::mem::take(&mut world.traps.holds)
        .into_iter()
        .partition::<Vec<_>, _>(|hold| hold.next <= now.tick);
    world.traps.holds = later;
    for hold in due {
        if still_held(world, clients, hold, now) {
            world.traps.holds.push(Hold {
                next: hold.next + ms_ticks(HOLD_STEP_MS),
                ..hold
            });
        }
    }
}

/// Whether `hold` keeps its creature another second.
fn still_held(world: &mut ServerWorld, clients: &mut [Client], hold: Hold, now: TrapNow) -> bool {
    let cell = (i64::from(hold.cell.0), i64::from(hold.cell.1));
    let effect = held(hold.tangle, HOLD_STEP_MS, now.tick);
    match hold.victim {
        Victim::Player(id) => {
            let client = clients
                .iter_mut()
                .find(|c| c.entity_id() == id && !c.is_gone());
            let Some(client) = client else {
                return false;
            };
            let here = client.visit.as_ref().and_then(|visit| visit.trap_here());
            if here != Some((hold.place, hold.cell)) {
                return false;
            }
            let body = trapped::trap_body(client, now.tick);
            if breaks_free(hold, &body, now) {
                return false;
            }
            trapped::lay_trap_effect(client, effect, now.tick);
            client.send_sheet(now.tick);
            true
        }
        Victim::Mob { place, id } => {
            let at = held_mob(world, place, id).map(|(spot, _, _)| spot.cell());
            let body = mobs::trap_mob_body(world, place, id);
            let Some(body) = body.filter(|_| at == Some(cell)) else {
                return false;
            };
            !breaks_free(hold, &body, now) && entangle_mob(world, place, id, vec![effect], now.tick)
        }
        Victim::Nobody => false,
    }
}

/// Whether `body` breaks free of `hold` this second.
fn breaks_free(hold: Hold, body: &super::TrapBody, now: TrapNow) -> bool {
    let a = &body.attributes;
    let roll = roll(hold.trap, body.id, now.ms, "free");
    let climbing = body.climbing;
    gets_free(
        hold.device,
        hold.quality,
        (a.strength, a.agility),
        climbing,
        roll,
    )
}
