//! An area taking blocks in and letting them go: their mobs made, kept and
//! brought back.

use shared::mob::{Memory, raid_near, wild_mob_id, wild_spawns};
use shared::rng::Seed;
use shared::wilderness::BlockPos;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use super::super::let_go::leave_carried;
use super::super::{Doing, Mob, Population, dressed};
use super::core::Core;
use super::{AREA_BLOCKS, Area, WILD_BLOCK_KEPT, place, resets, site_mobs, trails};
use crate::ServerWorld;
use crate::sites::{AreaGround, Sides};
use crate::storage::SiteId;

/// Centres `area` on `core` (a player in it at `at`): its level is made round
/// them, and it lets go of the blocks it no longer needs, with the mobs
/// standing in them. `take_in` gives it the rest.
pub(super) fn centre(world: &mut ServerWorld, area: u32, core: Core, at: (i64, i64)) {
    let block = world.wilderness.wild.block_of(at.0, at.1);
    let sides = Sides {
        west: block.x - core.min.x + AREA_BLOCKS,
        north: block.y - core.min.y + AREA_BLOCKS,
        east: core.max.x - block.x + AREA_BLOCKS,
        south: core.max.y - block.y + AREA_BLOCKS,
    };
    let AreaGround {
        level,
        relief,
        mirrors,
    } = crate::sites::area_level(world, at, sides);
    let columns = world.wilderness.wild.block_columns();
    let areas = &mut world.wilderness.areas;
    areas.areas.insert(area, Area { core, at, mirrors });
    let mut wanted = core.blocks(columns);
    let held = held_by(world, area);
    for &block in held.difference(&wanted) {
        world.wilderness.areas.owner.remove(&block);
        resets::been_near(world, block);
    }
    let areas = &world.wilderness.areas;
    wanted.retain(|block| areas.owner.get(block).is_none_or(|&owner| owner == area));
    let population = world
        .populations
        .0
        .entry(place(area))
        .or_insert_with(|| empty(level.clone()));
    population.level = level;
    population.relief = Some(relief);
    // Those standing outside what it holds now are kept with their block.
    let wild = &world.wilderness.wild;
    let (staying, leaving): (Vec<Mob>, Vec<Mob>) = std::mem::take(&mut population.mobs)
        .into_iter()
        .partition(|mob| wanted.contains(&wild.block_of(mob.position.0, mob.position.1)));
    population.mobs = staying;
    population
        .due
        .retain(|(_, id)| population.mobs.iter().any(|mob| mob.id == *id));
    keep(world, leaving);
}

/// The blocks `area` holds.
fn held_by(world: &ServerWorld, area: u32) -> BTreeSet<BlockPos> {
    let owner = &world.wilderness.areas.owner;
    let held = owner.iter().filter(|&(_, &owner)| owner == area);
    held.map(|(&block, _)| block).collect()
}

/// `area` takes in every block it needs that nobody holds, with the mobs
/// kept there or made new, and the mobs kept in blocks it holds already.
pub(super) fn take_in(world: &mut ServerWorld, area: u32) {
    let Some(&Area { core, at, .. }) = world.wilderness.areas.areas.get(&area) else {
        return;
    };
    let seed = world.pois_seed().derive("wild mobs");
    for block in core.blocks(world.wilderness.wild.block_columns()) {
        let areas = &mut world.wilderness.areas;
        let taken = match areas.owner.get(&block) {
            Some(&owner) if owner != area => continue,
            Some(_) => false,
            None => areas.owner.insert(block, area).is_none(),
        };
        let back = areas.kept.remove(&block).map(|(mobs, _)| mobs);
        let new = match taken {
            true => {
                world.wilderness.areas.taken.insert(block);
                spawned(world, seed, block, at)
            }
            false => Vec::new(),
        };
        let tick = world.action_clock.ticks();
        let Some(population) = world.populations.0.get_mut(&place(area)) else {
            return;
        };
        // Made new: they have been about lately, and left their scent.
        trails::lay_trails(population, seed, &new, tick);
        for mob in back.into_iter().flatten().chain(new) {
            // A mob kept while chasing carries on as it was.
            if mob.doing != Doing::Idle {
                population.due.insert((tick, mob.id));
            }
            population.mobs.push(mob);
        }
    }
}

/// Joins area `from` to `to`, whose players they now share: its blocks and
/// everyone in it, as they are.
pub(super) fn join(world: &mut ServerWorld, from: u32, to: u32) {
    let areas = &mut world.wilderness.areas;
    areas.areas.remove(&from);
    for owner in areas.owner.values_mut().filter(|owner| **owner == from) {
        *owner = to;
    }
    world.traps.moved(place(from), place(to));
    let Some(gone) = world.populations.0.remove(&place(from)) else {
        return;
    };
    let Some(population) = world.populations.0.get_mut(&place(to)) else {
        return keep(world, gone.mobs);
    };
    population.mobs.extend(gone.mobs);
    population.due.extend(gone.due);
    population.noises.extend(gone.noises);
    population.sounds.extend(gone.sounds);
    population.last_at.extend(gone.last_at);
    population.scents.join(gone.scents);
    population.hives.0.extend(gone.hives.0);
}

/// Lets an area go: everyone in it is kept with the block they stand in.
pub(super) fn close(world: &mut ServerWorld, area: u32) {
    world.wilderness.areas.areas.remove(&area);
    for block in held_by(world, area) {
        world.wilderness.areas.owner.remove(&block);
        resets::been_near(world, block);
    }
    if let Some(population) = world.populations.0.remove(&place(area)) {
        keep(world, population.mobs);
    }
}

/// Mobs let go of by an area, kept with the block each stands in, from now;
/// companions for their owners to take up this tick (`parted.rs`).
fn keep(world: &mut ServerWorld, mobs: Vec<Mob>) {
    let now = Instant::now();
    let maps = &mut world.wilderness;
    // Someone escorted isn't kept: it comes back by its quester (`escortee`);
    // nor are a quest's extras.
    let stays = |mob: &Mob| mob.escort.is_none() && !mob.is_extra();
    let (companions, mobs): (Vec<Mob>, Vec<Mob>) =
        (mobs.into_iter()).partition(|mob| mob.companion.is_some());
    maps.areas.part(companions);
    let (staying, going): (Vec<Mob>, Vec<Mob>) = mobs.into_iter().partition(stays);
    for mob in &going {
        leave_carried(world, place(0), mob);
    }
    let maps = &mut world.wilderness;
    for mut mob in staying {
        mob.stand_down();
        let block = maps.wild.block_of(mob.position.0, mob.position.1);
        let kept = maps
            .areas
            .kept
            .entry(block)
            .or_insert_with(|| (Vec::new(), now));
        kept.0.push(mob);
        kept.1 = now;
    }
}

/// Lets go for good of blocks kept longer than `WILD_BLOCK_KEPT`: their mobs'
/// homes may make them again.
pub(super) fn forget_old(world: &mut ServerWorld, now: Instant) {
    let maps = &mut world.wilderness;
    let old: Vec<BlockPos> = maps
        .areas
        .kept
        .iter()
        .filter(|(_, (_, since))| now.duration_since(*since) >= WILD_BLOCK_KEPT)
        .map(|(&block, _)| block)
        .collect();
    let mut unkept = Vec::new();
    for block in old {
        let Some((mobs, _)) = maps.areas.kept.remove(&block) else {
            continue;
        };
        for mob in mobs.iter().filter(|mob| mob.is_kept()) {
            maps.gone(mob.home);
            maps.areas.take_gear(mob.id);
        }
        unkept.extend(mobs.into_iter().filter(|mob| !mob.is_kept()));
    }
    for mob in &unkept {
        leave_carried(world, place(0), mob);
    }
}

/// A block's own mobs, and those of a site set in whose homes are in it
/// (`site_mobs`), made new (in the frame of a player at `at`), unless
/// some of them are about already or have died (and it hasn't reset since).
fn spawned(world: &mut ServerWorld, seed: Seed, block: BlockPos, at: (i64, i64)) -> Vec<Mob> {
    if world.wilderness.areas.living.contains_key(&block) {
        return Vec::new();
    }
    let land = world.wilderness.wild.habitat_of(block);
    let width = world.wilderness.wild.width();
    let roster = world.pois.roster();
    // A bandit camp near by raids the roads (Bestiary plan PR 4), until its
    // bounty clears it (PR 5).
    let (x, y, _, _) = world.wilderness.wild.block_bounds(block);
    let cleared = &world.quests.cleared_camps;
    let chunk = world.wilderness.wild.chunk_of(x, y);
    let raid = raid_near(&world.pois, chunk, |camp| cleared.contains(&camp));
    let plan = wild_spawns(
        seed,
        block,
        world.wilderness.block(block, &world.herbs),
        land,
        roster,
        raid,
    );
    resets::reset_if_due(world, seed, block, &plan);
    let made_at = world.made_now();
    let saved = world.site(SiteId::Wilderness).levels.get(&0);
    let dead = saved.map(|level| level.dead.clone()).unwrap_or_default();
    let records: BTreeMap<_, _> = saved.map(|level| level.records.clone()).unwrap_or_default();
    // Into the frame of the player the area is round.
    let turns = (at.0 - block.x * shared::wilderness::BLOCK_SIZE + width / 2).div_euclid(width);
    let mut mobs: Vec<Mob> = plan
        .into_iter()
        .filter(|spawn| !dead.contains(&spawn.number))
        .map(|spawn| {
            let id = wild_mob_id(seed, spawn.number);
            let record = records.get(&id);
            let carrying = record
                .and_then(|record| record.gear.clone())
                .unwrap_or_else(|| {
                    dressed(
                        spawn.kind,
                        &spawn.attributes,
                        &spawn.gear,
                        spawn.coins,
                        made_at,
                        &land,
                    )
                });
            if record.is_none_or(|record| record.gear.is_none()) {
                let areas = &mut world.wilderness.areas;
                areas.keep_gear(id, spawn.kind, &carrying);
            }
            let position = (spawn.position.0 + turns * width, spawn.position.1);
            let spawn = shared::mob::Spawn { position, ..spawn };
            Mob {
                memory: record.map_or_else(Memory::default, |r| r.memory.clone()),
                wild: true,
                ..Mob::new(id, &spawn, &carrying, 0)
            }
        })
        .collect();
    mobs.extend(site_mobs::site_mobs(world, block, turns * width));
    if !mobs.is_empty() {
        world
            .wilderness
            .areas
            .living
            .insert(block, mobs.len() as u32);
    }
    mobs
}

/// A new area's population, with no one in it yet.
fn empty(level: shared::dungeon::Level) -> Population {
    Population {
        mobs: Vec::new(),
        level,
        relief: None,
        doors: None,
        due: Default::default(),
        away: 0,
        empty_since: None,
        stairs: Vec::new(),
        scents: Default::default(),
        last_at: BTreeMap::new(),
        noises: Vec::new(),
        sounds: Vec::new(),
        hives: Default::default(),
    }
}
