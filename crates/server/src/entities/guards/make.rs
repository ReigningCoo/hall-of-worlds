//! Bringing a dark gate the guards it lacks.

use std::collections::BTreeSet;

use shared::dark_gate::{PLAYER_QUARTERS, companion_quarters};
use shared::mob::Spawn;
use shared::movement::mob_can_stand;
use shared::wilderness::BlockPos;

use super::super::made::GUARD_NUMBERS;
use super::super::{Mob, dressed, nearest_free};
use super::GateGuard;
use super::near::{Near, gate_cell};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::storage::SiteId;

/// Makes the guards that gate `entrance` of `planet` should have and hasn't,
/// if a live area holds it and someone there is held back by dark gates. At
/// their posts if its block is among those just `taken` in; later, while it
/// is `dark`, out of the gate when nobody sees it.
pub(super) fn bring(
    clients: &[Client],
    world: &mut ServerWorld,
    (planet, entrance, dark): (u32, u8, bool),
    taken: &BTreeSet<BlockPos>,
) {
    let Some(cell) = gate_cell(world, entrance, 0) else {
        return;
    };
    let block = world.wilderness.wild.block_of(cell.0, cell.1);
    let Some((area, at)) = world.wilderness.areas.holding(block) else {
        return;
    };
    let first = taken.contains(&block);
    if !first && !dark {
        return;
    }
    let near = Near::of(clients, area);
    if !near.held_back {
        return;
    }
    let Some(now) = world.dark_gates.guards(planet) else {
        return;
    };
    let place = (SiteId::Wilderness, area);
    // While it recovers, only those who were there before.
    let against = match dark {
        true => {
            let here = near.players() * PLAYER_QUARTERS + helpers(world, place);
            let against = if first { here } else { here.max(now.against) };
            world.dark_gates.guards_face(planet, against);
            against
        }
        false => now.against,
    };
    if against == 0 {
        return;
    }
    let about = about(world, entrance);
    let lacks = |slot: &u32| !about.contains(slot) && !now.down.contains(slot);
    let slots: Vec<u32> = (0..now.guards.count(against)).filter(lacks).collect();
    let Some(gate) = gate_cell(world, entrance, at.0).filter(|_| !slots.is_empty()) else {
        return;
    };
    let (made_at, tick) = (world.made_now(), world.action_clock.ticks());
    let land = world.wilderness.wild.habitat_of(block);
    let Some(population) = world.populations.0.get_mut(&place) else {
        return;
    };
    for slot in slots {
        let level = &population.level;
        let standing: BTreeSet<_> = population.mobs.iter().map(|mob| mob.position).collect();
        let free = |cell: (i64, i64)| {
            let there = mob_can_stand(level, cell.0, cell.1) && !standing.contains(&cell);
            let near = || nearest_free(level, cell, |cell| standing.contains(&cell));
            there.then_some(cell).or_else(near)
        };
        let (off, watches) = now.guards.post(slot);
        let post = free((gate.0 + off.0, gate.1 + off.1));
        let from = if first { post } else { free(gate) };
        let (Some(post), Some(from)) = (post, from) else {
            continue;
        };
        if !first && near.see(level, from) {
            return;
        }
        let spawn = Spawn {
            number: GUARD_NUMBERS + slot,
            ..now.guards.spawn(slot, against, post)
        };
        let carrying = dressed(
            spawn.kind,
            &spawn.attributes,
            &spawn.gear,
            0,
            made_at,
            &land,
        );
        let mut mob = Mob {
            guard: Some(GateGuard {
                entrance,
                slot,
                post,
                watches,
                roused: false,
                leaving: false,
                gone_at: None,
            }),
            heading: watches,
            ..Mob::new(new_id(), &spawn, &carrying, 0)
        };
        if from != post {
            mob.put(from);
            mob.walk_to(post, tick);
        }
        population.add_mob(mob, tick);
    }
}

/// What players' companions about in `place` count for.
fn helpers(world: &ServerWorld, place: (SiteId, u32)) -> u32 {
    let mobs = world.populations.0.get(&place).map(|here| &here.mobs);
    (mobs.into_iter().flatten())
        .filter_map(|mob| mob.companion())
        .map(|tie| companion_quarters(tie.kind))
        .sum()
}

/// Which of gate `entrance`'s guards are about, on ground kept too.
fn about(world: &ServerWorld, entrance: u8) -> BTreeSet<u32> {
    let live = world.populations.0.values().flat_map(|here| &here.mobs);
    live.chain(world.wilderness.areas.kept_mobs())
        .filter_map(|mob| mob.guard.as_ref())
        .filter(|guard| guard.entrance == entrance)
        .map(|guard| guard.slot)
        .collect()
}
