//! The bottles mobs drank from this tick, emptied in what they carry once
//! every level has had its turn (as archers' swaps are, `archer::swap`, as
//! only the world holds their gear): each empty bottle back in its gear, or
//! at its feet with no room, the mob worked out again from it
//! (`Mob::regear`), and everyone who sees it seeing it drink.

use shared::id::Id;
use shared::item::{Inventory, Item, StackLimits};
use shared::item_form::ItemForm;
use shared::protocol::Busy;

use super::super::super::gear::record_of;
use super::super::super::{Mob, desire};
use crate::ServerWorld;
use crate::combat::ticks_for;
use crate::ids::new_id;
use crate::storage::SiteId;

/// One mob's drinks this tick, to be made in its gear.
struct Drank {
    place: (SiteId, u32),
    site: SiteId,
    keep: (Id, u32, (i64, i64)),
    body: (shared::spot::Spot, shared::creature::Size),
    stacks: Vec<Id>,
    ticks: u32,
}

/// Empties the bottles mobs drank from this tick at `tick`.
pub(in crate::entities) fn make_drinks(world: &mut ServerWorld, tick: u64) {
    let mut drank = Vec::new();
    for (&place, population) in &mut world.populations.0 {
        for mob in &mut population.mobs {
            let stacks = std::mem::take(&mut mob.fight.drink.drunk);
            if stacks.is_empty() {
                continue;
            }
            let cost = shared::energy::handling_cost(shared::potion::POTION_GRAMS);
            drank.push(Drank {
                place,
                site: mob.kept_with(place.0),
                keep: (mob.id, mob.home_level, mob.home),
                body: (mob.spot, mob.size()),
                ticks: ticks_for(cost, mob.speed) as u32,
                stacks,
            });
        }
    }
    for one in drank {
        world.busy.push((one.keep.0, Busy::Drink, one.ticks));
        // A companion's gear is its own (companions plan PR 13).
        let companion = world.edit_companion_gear(one.place, one.keep.0, |gear| {
            empty_bottles(gear, &one.stacks)
        });
        // One whose gear isn't kept (developer tools') drank from nothing.
        let found = match companion {
            Some(dropped) => Some((None, dropped)),
            None => emptied(world, one.site, one.keep, &one.stacks)
                .map(|(gear, dropped)| (Some(gear), dropped)),
        };
        let Some((gear, dropped)) = found else {
            continue;
        };
        if !dropped.is_empty() {
            let index = desire::ground_index(one.place);
            let level = world.site_mut(one.place.0).levels.entry(index).or_default();
            let (spot, size) = one.body;
            crate::ground::drop_at(&mut level.ground, size, spot, dropped);
        }
        if let (Some(gear), Some(mob)) = (gear, mob_mut(world, one.place, one.keep.0)) {
            mob.regear(&gear, tick);
        }
    }
}

/// Takes a bottle from each of `stacks` in the gear of mob `keep` kept on
/// `site`, giving it back empty: the gear after, and the empty bottles with
/// no room.
fn emptied(
    world: &mut ServerWorld,
    site: SiteId,
    keep: (Id, u32, (i64, i64)),
    stacks: &[Id],
) -> Option<(Inventory, Vec<Item>)> {
    let gear = record_of(world, site, keep).gear.as_mut()?;
    let dropped = empty_bottles(gear, stacks);
    Some((gear.clone(), dropped))
}

/// Takes a bottle from each of `stacks` in `gear`, giving it back empty:
/// the empty bottles with no room.
fn empty_bottles(gear: &mut Inventory, stacks: &[Id]) -> Vec<Item> {
    let mut dropped = Vec::new();
    for &stack in stacks {
        let Some(mut bottle) = gear.take_one(stack, &mut new_id) else {
            continue;
        };
        if let Some(ItemForm::Bottle(form)) = &bottle.form {
            bottle.form = Some(ItemForm::Bottle(form.refilled(None)));
        }
        bottle.quality = None;
        if let Err(bottle) = gear.give(bottle, StackLimits::default(), &mut new_id) {
            dropped.push(bottle);
        }
    }
    dropped
}

fn mob_mut(world: &mut ServerWorld, place: (SiteId, u32), id: Id) -> Option<&mut Mob> {
    let population = world.populations.0.get_mut(&place)?;
    population.mobs.iter_mut().find(|mob| mob.id == id)
}
