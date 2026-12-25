//! Which area holds each block, where several want it: that of the player
//! standing nearest, so everyone has the creatures round them in their own.
//! Those standing in a block that changes hands go with it, as they are.

use shared::wilderness::BlockPos;
use std::collections::BTreeMap;

use super::super::Mob;
use super::parties::Walker;
use super::{blocks, place, resets};
use crate::ServerWorld;

/// Which area is to hold each block that any wants.
pub(super) type Claims = BTreeMap<BlockPos, u32>;

/// Works out who is to hold what for `walkers`, each in the area given with
/// them, and hands over the blocks held by another area until now, with the
/// mobs in them. Blocks nobody wants are let go of, and mobs standing in none
/// are kept with the block they are in. Blocks nobody holds yet are left for
/// `blocks::take_in`.
pub(super) fn share(world: &mut ServerWorld, walkers: &[(u32, Walker)]) -> Claims {
    let claims = claims(world, walkers);
    let held: Vec<(BlockPos, u32)> = (world.wilderness.areas.owner.iter())
        .map(|(&block, &owner)| (block, owner))
        .collect();
    for (block, owner) in held {
        match claims.get(&block) {
            Some(&area) if area == owner => {}
            Some(&area) => {
                world.wilderness.areas.owner.insert(block, area);
            }
            None => {
                world.wilderness.areas.owner.remove(&block);
                resets::been_near(world, block);
            }
        }
    }
    let areas: Vec<u32> = world.wilderness.areas.areas.keys().copied().collect();
    let mut going = Vec::new();
    for area in areas {
        going.extend(leaving(world, area, &claims));
    }
    let mut left = Vec::new();
    for (mob, to, due) in going {
        let to = to.and_then(|area| world.populations.0.get_mut(&place(area)));
        match to.filter(|there| there.level.contains(mob.position.0, mob.position.1)) {
            Some(there) => {
                there.due.extend(due.map(|tick| (tick, mob.id)));
                there.mobs.push(mob);
            }
            None => left.push(mob),
        }
    }
    blocks::keep(world, left);
    claims
}

/// The area of the walker nearest each block, of the areas round which it
/// lies; of two as near, the one holding it already.
fn claims(world: &ServerWorld, walkers: &[(u32, Walker)]) -> Claims {
    let columns = world.wilderness.wild.block_columns();
    let areas = &world.wilderness.areas;
    let mut best: BTreeMap<BlockPos, (i64, bool, u32)> = BTreeMap::new();
    for (&area, held) in &areas.areas {
        for block in held.core.blocks(columns) {
            let apart = |walker: &Walker| {
                let x = (walker.block.x - block.x).rem_euclid(columns);
                let x = x.min(columns - x);
                x.max((walker.block.y - block.y).abs())
            };
            let near = walkers.iter().filter(|(theirs, _)| *theirs == area);
            let Some(near) = near.map(|(_, walker)| apart(walker)).min() else {
                continue;
            };
            let claim = (near, areas.owner.get(&block) != Some(&area), area);
            let least = best.entry(block).or_insert(claim);
            *least = claim.min(*least);
        }
    }
    (best.into_iter())
        .map(|(block, (_, _, area))| (block, area))
        .collect()
}

/// A mob on its way out of an area: to which one, if another holds the block
/// it stands in, and when it was next to act, if it was.
type Leaving = (Mob, Option<u32>, Option<u64>);

/// Takes out of `area` those standing in blocks it doesn't hold. A companion,
/// someone escorted and a quest's extra stay while they are still on its
/// level: they go by whose they are, not by the ground.
fn leaving(world: &mut ServerWorld, area: u32, claims: &Claims) -> Vec<Leaving> {
    let wild = &world.wilderness.wild;
    let Some(population) = world.populations.0.get_mut(&place(area)) else {
        return Vec::new();
    };
    let level = &population.level;
    let to = |mob: &Mob| claims.get(&wild.block_of(mob.position.0, mob.position.1));
    let stays = |mob: &Mob| {
        let bound = mob.companion.is_some() || mob.escort.is_some() || mob.is_extra();
        to(mob) == Some(&area)
            || bound && to(mob).is_some() && level.contains(mob.position.0, mob.position.1)
    };
    let (staying, going): (Vec<Mob>, Vec<Mob>) =
        (std::mem::take(&mut population.mobs).into_iter()).partition(stays);
    if going.is_empty() {
        population.mobs = staying;
        return Vec::new();
    }
    let going: Vec<Leaving> = (going.into_iter())
        .map(|mob| {
            let to = to(&mob).copied();
            let due = (population.due.iter()).find(|(_, id)| *id == mob.id);
            let due = due.map(|&(tick, _)| tick);
            (mob, to, due)
        })
        .collect();
    population.mobs = staying;
    population
        .due
        .retain(|(_, id)| population.mobs.iter().any(|mob| mob.id == *id));
    going
}
