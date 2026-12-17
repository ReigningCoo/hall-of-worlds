//! An archer choosing to swap what it holds (mob combat abilities plan PR
//! 1): its sidearm drawn when it has nothing to shoot or is cornered, what it
//! shoots with taken back once it has ammunition and room. The turn pays for
//! the swap (worked out on a copy of its gear, `Archery::of`), and the swap
//! is made in its saved gear once every level has had its turn
//! (`make_swaps`), as only the world holds that.

use shared::id::Id;
use shared::item::{Inventory, Item};

use super::super::Mob;
use super::super::gear::record_of;
use super::stow;
use super::turn::TOO_NEAR;
use crate::ServerWorld;
use crate::storage::SiteId;

/// Further than this many cells from its enemy, an archer with its sidearm
/// drawn and ammunition left swaps back: room to step back and shoot.
pub(in super::super) const SWAP_BACK_FROM: i64 = TOO_NEAR + 2;

/// A swap chosen, to be made in the mob's gear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Swap {
    /// What it shoots with into its pack, `sidearm` into a hand.
    Draw { launcher: Id, sidearm: Id },
    /// The sidearm put away, `launcher` back in its hands.
    Back { launcher: Id },
}

/// `mob` draws its sidearm, out of ammunition (`empty`) or cornered: what
/// it costs, or `None` if it has none it can draw (it fights with what it
/// holds). It lets go of what it shoots with only when it is empty.
pub(super) fn draw_turn(mob: &mut Mob, empty: bool) -> Option<u32> {
    let archery = mob.archery.as_mut()?;
    let sidearm = archery.sidearm.filter(|sidearm| empty || !sidearm.drops)?;
    let launcher = archery.weapon.id;
    archery.swap = Some(Swap::Draw {
        launcher,
        sidearm: sidearm.weapon,
    });
    Some(sidearm.cost)
}

/// `mob`, with its sidearm drawn `apart` cells from its enemy, swaps back if
/// it has something to shoot and room: what it costs, or `None` to fight on
/// with the sidearm.
pub(super) fn swap_back_turn(mob: &mut Mob, apart: i64) -> Option<u32> {
    let archery = mob.archery.as_mut()?;
    let cost = archery.back?;
    if apart <= SWAP_BACK_FROM || archery.left == 0 || archery.quiver.is_none() {
        return None;
    }
    let launcher = archery.weapon.id;
    archery.swap = Some(Swap::Back { launcher });
    Some(cost)
}

/// Makes the swaps mobs chose this tick in what they carry, and works each
/// mob out again from it (`Mob::regear`); what one let go of falls at its
/// feet. One whose gear isn't kept (made by developer tools) can't swap: it
/// forgets the swap.
pub(in super::super) fn make_swaps(world: &mut ServerWorld, tick: u64) {
    let mut chosen = Vec::new();
    for (&place, population) in &mut world.populations.0 {
        for mob in &mut population.mobs {
            let Some(swap) = mob.archery.as_mut().and_then(|archery| archery.swap.take()) else {
                continue;
            };
            let keep = (mob.id, mob.home_level, mob.home);
            chosen.push((
                place,
                mob.kept_with(place.0),
                keep,
                (mob.spot, mob.size()),
                swap,
            ));
        }
    }
    for (place, site, keep, (spot, size), swap) in chosen {
        // A companion's gear is its own (companions plan PR 13).
        let companion = world.edit_companion_gear(place, keep.0, |gear| swap_in(gear, swap));
        let made = match companion {
            Some(dropped) => dropped.map(|dropped| (None, dropped)),
            None => swapped(world, site, keep, swap).map(|(gear, dropped)| (Some(gear), dropped)),
        };
        let Some((gear, dropped)) = made else {
            if let Some(archery) = mob_mut(world, place, keep.0).and_then(|m| m.archery.as_mut()) {
                (archery.sidearm, archery.back) = (None, None);
            }
            continue;
        };
        if let Some(item) = dropped {
            let index = super::super::desire::ground_index(place);
            let level = world.site_mut(place.0).levels.entry(index).or_default();
            crate::ground::drop_at(&mut level.ground, size, spot, [item]);
        }
        if let (Some(gear), Some(mob)) = (gear, mob_mut(world, place, keep.0)) {
            mob.regear(&gear, tick);
        }
    }
}

/// Makes `swap` in the gear of mob `keep` kept on `site`: the gear after,
/// and anything let go of.
fn swapped(
    world: &mut ServerWorld,
    site: SiteId,
    keep: (Id, u32, (i64, i64)),
    swap: Swap,
) -> Option<(Inventory, Option<Item>)> {
    let gear = record_of(world, site, keep).gear.as_mut()?;
    let dropped = swap_in(gear, swap)?;
    Some((gear.clone(), dropped))
}

/// Makes `swap` in `gear`: anything let go of, or `None` if it can't be made.
fn swap_in(gear: &mut Inventory, swap: Swap) -> Option<Option<Item>> {
    Some(match swap {
        Swap::Draw { launcher, sidearm } => stow::draw(gear, launcher, sidearm)?.1,
        Swap::Back { launcher } => stow::swap_back(gear, launcher).map(|_| None)?,
    })
}

fn mob_mut(world: &mut ServerWorld, place: (SiteId, u32), id: Id) -> Option<&mut Mob> {
    let population = world.populations.0.get_mut(&place)?;
    population.mobs.iter_mut().find(|mob| mob.id == id)
}
