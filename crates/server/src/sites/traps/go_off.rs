//! A trap going off (traps plan PR 4): its sequence worked out at once by
//! the shared rule (`shared::trap::firing`), the first trap sprung now and
//! the rest kept to go off a step apart (`run.rs`), each checked again
//! then, so one disarmed or made safe meanwhile stops the sequence.
//! Springing it uses it up, arms it again or leaves it (`SetTrap::went_off`),
//! an alarm is heard, and whoever it catches is hit (`catches.rs`). A player
//! who sets a trap off knows it from then on, kind and all (`known.rs`).
//! Set off as one player's message is answered, it reaches the others later
//! in the tick (`Reaching`). What it shows round it is kept to be told
//! (`burst.rs`), and a flaming trap burns on
//! (`fire.rs`, traps plan PR 8).

use shared::trap::{TrapPiece, alarm_noise, area_cells, firing};

use super::{
    Due, Reaching, Showing, TrapNow, TrapPlace, Victim, catches, is_ready, trap_mut, traps_on,
};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::make_noise;
use shared::id::Id;
use shared::spot::Spot;

/// Trap `id` on `place` is set off by `victim` at `now`: it goes off, and
/// the traps it links to after it, a step apart.
pub(crate) fn set_off(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, id): (TrapPlace, Id),
    victim: Victim,
    now: TrapNow,
) {
    let traps = traps_on(world, place).to_vec();
    let find = |id: Id| traps.iter().find(|trap| trap.id == id);
    if let (Victim::Player(who), Some(trap)) = (victim, find(id))
        && let Some(client) = clients.iter_mut().find(|c| c.entity_id() == who)
    {
        client.learn_trap(place, trap, true);
    }
    let ready = |id: Id| find(id).is_some_and(|trap| is_ready(world, trap, now));
    let fired = firing(id, |id| find(id).map(|trap| &trap.links), ready);
    for step in fired {
        match step.after_ms {
            0 => spring(world, clients, (place, step.trap), victim, now),
            after => world.traps.due.push(Due {
                place,
                trap: step.trap,
                due_ms: now.ms + u64::from(after),
                victim,
            }),
        }
    }
}

/// Trap `id` on `place` goes off at `now`, `victim` the one who set its
/// sequence off.
pub(crate) fn spring(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, id): (TrapPlace, Id),
    victim: Victim,
    now: TrapNow,
) {
    let Some(trap) = trap_mut(world, place, id) else {
        return;
    };
    let before = trap.clone();
    trap.went_off(now.ms);
    // A trigger does nothing itself but carry its sequence on.
    let TrapPiece::Device(device) = before.piece else {
        return;
    };
    let sprung = device.sprung();
    if let Some(burst) = device.burst() {
        let cells = area_cells(before.at.cell(), sprung.area);
        let showing = Showing::new(place, cells, burst, now);
        world.traps.showing.push(showing);
    }
    if sprung.burns {
        super::fire::burn(world, (place, &before), sprung.area, now);
    }
    if sprung.noise {
        let (x, y) = before.at.cell();
        let noise = alarm_noise(Spot::middle_of((i64::from(x), i64::from(y))));
        let from = (i64::from(x), i64::from(y));
        for (population, at) in world.on_levels((place.site, place.index, from)) {
            make_noise(world, population, noise.source, Spot::middle_of(at));
        }
    }
    catches::catch(world, clients, (place, &before), victim, now);
    if before.catches_players() && !sprung.shoots {
        world.traps.reaching.push(Reaching {
            place,
            trap: before,
            victim,
            met: clients.iter().map(|client| client.entity_id()).collect(),
        });
    }
}
