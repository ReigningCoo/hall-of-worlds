//! Safeties worked (traps plan PR 4): a lever pulled, a key turned,
//! something pushed into a hole by a player beside it who has found it
//! (`ClientMessage::Trap`,
//! in turn with their steps), a heat catch warmed by Fire landing on it
//! (`connections::cast`). A sky safety works by itself (`now.rs`). The
//! server answers nothing: what a player is told of traps comes with the
//! traps plan's PR 5 and their panel with PR 7. Disarming and setting are
//! asked for the same way (PR 6: `disarm.rs`, `set.rs`). A puzzle's part is
//! flipped the same way (trap puzzles plan PR 3: `parts.rs`).

use shared::combat::Wielded;
use shared::door::{carries_key, door_cost};
use shared::id::Id;
use shared::trap::{ByHand, SafetyKind, Setter, TrapAsk, Work, WorkRefused};

use super::{TrapNow, TrapPlace, trap_mut, traps_on};
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::Visit;

/// Works `work` on trap `id`'s safety on `place` at `now`.
pub(crate) fn work_safety(
    world: &mut ServerWorld,
    (place, id): (TrapPlace, Id),
    work: Work,
    now: TrapNow,
) -> Result<(), WorkRefused> {
    let trap = trap_mut(world, place, id).ok_or(WorkRefused::NotThatWay)?;
    let safety = trap.safety.ok_or(WorkRefused::NotThatWay)?;
    trap.safe = safety.work(work, trap.safe, now.ms)?;
    Ok(())
}

/// The traps on `place` whose safety is in `cell`, with what kind it is.
fn safeties_at(
    world: &mut ServerWorld,
    place: TrapPlace,
    cell: (i32, i32),
) -> Vec<(Id, SafetyKind)> {
    (traps_on(world, place).iter())
        .filter_map(|trap| {
            trap.safety
                .filter(|s| s.at == cell)
                .map(|s| (trap.id, s.kind))
        })
        .collect()
}

/// Fire has landed on the visit's cell `at`: every heat catch there is
/// warmed, and a flaming trap there catches fire on the next tick
/// (`fire.rs`). Whether a catch was warmed.
pub(crate) fn heat(world: &mut ServerWorld, visit: &Visit, at: (i64, i64)) -> bool {
    let Some((place, cell)) = visit.trap_cell(at) else {
        return false;
    };
    let now = TrapNow::of(world);
    super::kindle(world, place, cell, now.ms);
    let mut warmed = false;
    for (id, _) in safeties_at(world, place, cell) {
        warmed |= work_safety(world, (place, id), Work::Heat, now).is_ok();
    }
    warmed
}

/// Whether `client` has found the safety of trap `id` on `place`, or the trap
/// is their own.
fn knows_safety(client: &Client, world: &mut ServerWorld, (place, id): (TrapPlace, Id)) -> bool {
    let me = Setter::Character(client.entity_id());
    let known = client.remembered_trap(place, id);
    known.is_some_and(|known| known.safety)
        || traps_on(world, place)
            .iter()
            .any(|trap| trap.id == id && trap.setter == me)
}

/// `client` asks to work the safety in cell `at` beside them. Whether they
/// are still there, and what it cost (a door's opening, if anything was
/// worked).
pub(crate) fn answer_trap(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: TrapAsk,
) -> (bool, u32) {
    let (at, by) = match ask {
        TrapAsk::Work { at, by } => (at, by),
        _ if client.is_winding_up() => return (true, 0),
        TrapAsk::Disarm { trap } => return super::disarm::start_disarm(client, world, trap),
        TrapAsk::Set { item, at, after } => {
            return super::set::start_set(client, world, (item, at, after));
        }
    };
    let Some(visit) = &client.visit else {
        return (true, 0);
    };
    let (px, py) = visit.position();
    let (x, y) = (i64::from(at.0), i64::from(at.1));
    let beside = (x - px).abs().max((y - py).abs()) <= 1;
    let Some((place, cell)) = visit.trap_cell((x, y)).filter(|_| beside) else {
        return (true, 0);
    };
    let holding = [false, true]
        .into_iter()
        .any(|off_hand| Wielded::item_of(&client.inventory, off_hand).is_some());
    let now = TrapNow::of(world);
    if by == ByHand::Flip {
        let clients = std::slice::from_mut(client);
        let (flipped, first) = super::parts::flip_at(world, clients, (place, cell), now);
        // A puzzle solved for the first time is a deed for hirelings with
        // them (owner), not each time a part is moved off and on again.
        let stayed = !first || crate::companions::deed(client, world);
        return (stayed, if flipped { door_cost() } else { 0 });
    }
    let mut worked = false;
    for (id, kind) in safeties_at(world, place, cell) {
        if !knows_safety(client, world, (place, id)) {
            continue;
        }
        let work = match (by, kind) {
            (ByHand::Pull, _) => Work::Pull,
            (ByHand::Push, _) if holding => Work::Push,
            (ByHand::Turn, SafetyKind::Lock(lock)) if carries_key(&client.inventory, lock) => {
                Work::Turn(lock)
            }
            _ => continue,
        };
        worked |= work_safety(world, (place, id), work, now).is_ok();
    }
    (true, if worked { door_cost() } else { 0 })
}
