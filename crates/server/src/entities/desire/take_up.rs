//! Taking from a bag reached (mob behaviour plan PR 9; mob combat abilities
//! plan PR 7): the first thing in it worth it to the mob, whole. Food and
//! coins into what it carries (`MobRecord::carried`); gear into its
//! `MobRecord::gear` (`into_gear`), what it let go of falling at its feet,
//! and the mob worked out again (`Mob::regear`). Everyone who sees it sees
//! it stoop (`Busy::PickUp`). A scavenger with nothing there worth it eats
//! off a body at the place instead (`scavenge`). One of a race that bullies
//! its own kind may peck another by the food (`bully`). With nothing there worth it,
//! or no gear kept (developer tools' mobs), it passes the bag over a while.

use shared::behaviour::Behaviours;
use shared::grimoire::Grimoire;
use shared::protocol::Busy;

use super::super::Mob;
use super::super::gear::record_of;
use super::bully::bully;
use super::have::Have;
use super::into_gear::into_gear;
use super::scavenge::{EATING, eat, take_cut};
use super::worth::wanted_for;
use super::{PASS_OVER, Reached, ground_index};
use crate::ServerWorld;
use crate::storage::SiteId;

/// Each mob that `reached` its bag takes from it at `tick`.
pub(in crate::entities) fn take_up(
    world: &mut ServerWorld,
    reached: Vec<Reached>,
    (behaviours, grimoire): (&Behaviours, &Grimoire),
    tick: u64,
) {
    for one in reached {
        if super::fetch::fetch_one(world, &one) {
            continue;
        }
        if take_one(world, &one, (behaviours, grimoire), tick) {
            bully(world, &one, behaviours, tick);
        } else if !scavenge_one(world, &one, behaviours, tick)
            && let Some(mob) = mob_mut(world, one.place, one.mob)
        {
            mob.passed_over = Some((one.at, tick + PASS_OVER));
        }
    }
}

/// `one`'s mob takes the first thing worth it from its bag: whether it took
/// anything.
fn take_one(
    world: &mut ServerWorld,
    &Reached { place, mob, at }: &Reached,
    (behaviours, grimoire): (&Behaviours, &Grimoire),
    tick: u64,
) -> bool {
    let Some(found) = mob_mut(world, place, mob).map(|found| found.clone()) else {
        return false;
    };
    let desires = behaviours.of(found.kind).desires.clone();
    let level = world.site_mut(place.0).levels.entry(ground_index(place));
    let level = level.or_default();
    let Some(pile) = level.ground.get_mut(&at) else {
        return false;
    };
    let have = Have::of(&found, grimoire);
    let Some((index, desire)) = (pile.iter().enumerate())
        .find_map(|(index, item)| Some((index, wanted_for(&have, &desires, item)?)))
    else {
        return false;
    };
    let item = pile.remove(index);
    if pile.is_empty() {
        level.ground.remove(&at);
    }
    let keep = (found.id, found.home_level, found.home);
    let record = record_of(world, found.kept_with(place.0), keep);
    record.memory = found.memory.clone();
    let mut dropped = Vec::new();
    if desire.for_gear() {
        let taken = match record.gear.as_mut() {
            Some(gear) => into_gear(gear, desire, item).map(|off| (gear.clone(), off)),
            None => Err(item),
        };
        match taken {
            Ok((gear, off)) => {
                dropped = off;
                if let Some(mob) = mob_mut(world, place, found.id) {
                    mob.regear(&gear, tick);
                }
            }
            Err(item) => {
                put_back(world, place, at, item);
                return false;
            }
        }
    } else {
        record.carried.push(item);
    }
    if !dropped.is_empty() {
        let level = world.site_mut(place.0).levels.entry(ground_index(place));
        let ground = &mut level.or_default().ground;
        crate::ground::drop_at(ground, found.size(), found.spot, dropped);
    }
    world
        .busy
        .push((found.id, Busy::PickUp, Busy::PICK_UP_TICKS));
    true
}

/// `one`'s mob, if its race scavenges, eats a cut off a body at its place
/// (`scavenge`): whether it did.
fn scavenge_one(
    world: &mut ServerWorld,
    &Reached { place, mob, at }: &Reached,
    behaviours: &Behaviours,
    tick: u64,
) -> bool {
    let Some(kind) = mob_mut(world, place, mob).map(|found| found.kind) else {
        return false;
    };
    if !behaviours.of(kind).scavenges {
        return false;
    }
    let level = world.site_mut(place.0).levels.entry(ground_index(place));
    if !take_cut(level.or_default(), at) {
        return false;
    }
    if let Some(found) = mob_mut(world, place, mob) {
        eat(found, tick);
    }
    let (busy, ticks) = EATING;
    world.busy.push((mob, busy, ticks));
    true
}

/// Lays `item` back where it was taken from.
fn put_back(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    at: shared::spot::Spot,
    item: shared::item::Item,
) {
    let level = world.site_mut(place.0).levels.entry(ground_index(place));
    crate::ground::lay_at(&mut level.or_default().ground, at, [item]);
}

fn mob_mut(world: &mut ServerWorld, place: (SiteId, u32), id: shared::id::Id) -> Option<&mut Mob> {
    let population = world.populations.0.get_mut(&place)?;
    population.mobs.iter_mut().find(|mob| mob.id == id)
}
