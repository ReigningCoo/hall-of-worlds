//! Traps every tick (traps plan PR 4): sequences' traps going off when due
//! (each checked again: one gone, spent or made safe since does nothing),
//! the held struggling (`holds.rs`), and each site level's mobs' moves into
//! a trap's cell (`stepped.rs`), fire reaching flaming traps and burning
//! (`fire.rs`), snares in the wilderness hunting (`hunt.rs`). The
//! wilderness's mobs set off nothing yet.

use std::collections::BTreeMap;

use super::{TrapNow, TrapPlace, is_ready, mob_stepped, spring, struggle, traps_on};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::trapped::mobs_for_traps;
use crate::storage::SiteId;

/// Every tick: what traps do.
pub(crate) fn run_traps(clients: &mut [Client], world: &mut ServerWorld) {
    let now = TrapNow::of(world);
    go_on(world, clients, now);
    super::fire::run_fire(world, clients, now);
    struggle(world, clients, now);
    watch_mobs(world, clients, now);
    super::hunt::hunt(world, now);
}

/// Sequences' traps due by `now` go off.
fn go_on(world: &mut ServerWorld, clients: &mut [Client], now: TrapNow) {
    let (due, later) = std::mem::take(&mut world.traps.due)
        .into_iter()
        .partition::<Vec<_>, _>(|due| due.due_ms <= now.ms);
    world.traps.due = later;
    for due in due {
        let trap = (traps_on(world, due.place).iter()).find(|trap| trap.id == due.trap);
        let trap = trap.cloned();
        if trap.is_some_and(|trap| is_ready(world, &trap, now)) {
            spring(world, clients, (due.place, due.trap), due.victim, now);
        }
    }
}

/// Mobs on site levels with traps that came into another cell since last
/// tick: the traps there they set off go off.
fn watch_mobs(world: &mut ServerWorld, clients: &mut [Client], now: TrapNow) {
    let places: Vec<(SiteId, u32)> = (world.populations.0.keys())
        .filter(|(site, _)| *site != SiteId::Wilderness)
        .copied()
        .collect();
    world
        .traps
        .mob_cells
        .retain(|place, _| places.contains(place));
    for (site, index) in places {
        let place = TrapPlace { site, index };
        if traps_on(world, place).is_empty() {
            world.traps.mob_cells.remove(&(site, index));
            continue;
        }
        let mobs = mobs_for_traps(world, (site, index));
        let cells: BTreeMap<_, _> = mobs.iter().map(|mob| (mob.id, mob.cell)).collect();
        let seen = world
            .traps
            .mob_cells
            .insert((site, index), cells)
            .unwrap_or_default();
        for mob in mobs {
            if seen.get(&mob.id).is_some_and(|&was| was != mob.cell) {
                mob_stepped(world, clients, (place, mob), now);
            }
        }
    }
}
