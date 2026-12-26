//! Mobs in the wilderness. Each player there is in a live area: the 5 × 5
//! blocks round the block it was centred on, with one population for all its
//! mobs (`(SiteId::Wilderness, area)`), good while they are in its middle
//! 3 × 3. Players near each other share one, round them all (`parties.rs`), so
//! they and the creatures there are all about together. A block belongs to one
//! area at a time, that of the player nearest it (`share.rs`), and what is
//! under way goes on as areas join and part (`follow.rs`). A block an area lets go of keeps its
//! mobs where they were, resting, for `WILD_BLOCK_KEPT` (owner), and an area
//! taking it in again within that time has them back as they were; after it,
//! they are let go, to start again at home. Only what changes is saved: who
//! died, and what they remember or were given (`LevelSave` of the
//! wilderness's level 0).

mod blocks;
mod core;
mod follow;
mod gear;
mod holding;
mod living;
mod parted;
mod parties;
mod places;
mod resets;
mod share;
mod site_mobs;
mod trails;
mod turned;

#[cfg(test)]
mod site_mobs_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod together_tests;
#[cfg(test)]
pub(crate) use site_mobs_tests::at_a_farm;
#[cfg(test)]
mod places_tests;

use shared::id::Id;
use shared::item::Inventory;
use shared::wilderness::BlockPos;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use self::core::Core;
use self::parties::{Party, Walker, parties};
use super::Mob;
use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::sites::{Mirror, Visit};
use crate::storage::SiteId;

pub(crate) use follow::MobPlaces;
pub(crate) use resets::touched;
pub(crate) use site_mobs::take_site_mobs_back;

/// How long a block nobody's area holds keeps its mobs (owner: so turning
/// back makes nothing vanish).
pub(crate) const WILD_BLOCK_KEPT: Duration = Duration::from_secs(5 * 60);

/// Blocks each side of those an area is round: it holds 5 × 5 round one.
const AREA_BLOCKS: i64 = 2;

/// Blocks each side of those an area is round that its players may be in
/// before it is centred again: its middle 3 × 3, so they never see past its
/// edge.
const INNER_BLOCKS: i64 = 1;

/// The wilderness's live areas, and the blocks they have let go of lately.
#[derive(Default)]
pub(crate) struct WildAreas {
    /// The last area's number (0 is "none yet").
    next: u32,
    areas: BTreeMap<u32, Area>,
    /// Which area holds each block.
    owner: BTreeMap<BlockPos, u32>,
    /// Blocks let go of, with the mobs that were in them and since when.
    kept: BTreeMap<BlockPos, (Vec<Mob>, Instant)>,
    /// How many of each home block's mobs are about (in an area or kept), so
    /// a block's mobs are made only when none of them is.
    living: BTreeMap<BlockPos, u32>,
    /// What those of the wilderness's own about were made with, by their ids,
    /// until something of theirs is saved (`gear.rs`).
    gear: BTreeMap<Id, Inventory>,
    /// Companions let go of with their blocks this tick (`parted.rs`).
    parted: Vec<Mob>,
    /// Blocks taken in since a dark gate's guards were last seen to.
    taken: BTreeSet<BlockPos>,
    /// Each player's area and block when blocks were last shared out.
    stood: Vec<(u32, BlockPos)>,
}

/// A live area.
#[derive(Debug)]
struct Area {
    core: Core,
    /// The cell of a player in it when it was last centred, whose frame round
    /// the planet its mobs are in.
    at: (i64, i64),
    /// The sites set into its level, whose cells are kept with them.
    mirrors: Vec<Mirror>,
}

/// Puts each player in the wilderness in a live area, moves areas with those
/// who walk out of their middle, and lets go of what nobody needs. Every tick,
/// before mobs act.
pub(crate) fn keep_wild_areas(clients: &mut [Client], world: &mut ServerWorld) {
    let mut visits: Vec<&mut Visit> = clients
        .iter_mut()
        .filter(|client| client.phase == Phase::Playing && !client.is_gone())
        .filter_map(|client| client.visit.as_mut())
        .filter(|visit| visit.is_wilderness())
        .collect();
    let walkers: Vec<Walker> = (visits.iter())
        .map(|visit| {
            let (at, area) = (visit.position(), visit.wild_area());
            let known = world.wilderness.areas.areas.contains_key(&area);
            Walker {
                area: if known { area } else { 0 },
                block: world.wilderness.wild.block_of(at.0, at.1),
                at,
            }
        })
        .collect();
    let parties = parties(&walkers);
    let areas = areas_for(world, &parties);
    let mut changed = false;
    // Areas nobody is to be in: joined to the one their players go to.
    let left: Vec<u32> = (world.wilderness.areas.areas.keys().copied())
        .filter(|area| !areas.contains(area))
        .collect();
    for area in left {
        changed = true;
        match parties.iter().position(|party| party.areas.contains(&area)) {
            Some(n) => blocks::join(world, area, areas[n]),
            None => blocks::close(world, area),
        }
    }
    let mut placed: Vec<(u32, Walker)> = walkers.iter().map(|&walker| (0, walker)).collect();
    for (party, &area) in parties.iter().zip(&areas) {
        let held = world.wilderness.areas.areas.get(&area);
        let does = held.is_some_and(|held| held.core.does_for(party.core));
        if !does {
            changed = true;
            blocks::centre(world, area, party.core, walkers[party.members[0]].at);
        }
        for &member in &party.members {
            visits[member].set_wild_area(area);
            placed[member].0 = area;
        }
    }
    let stood: Vec<(u32, BlockPos)> = (placed.iter())
        .map(|(area, walker)| (*area, walker.block))
        .collect();
    if changed || stood != world.wilderness.areas.stood {
        let claims = share::share(world, &placed);
        // Each takes in what nobody holds.
        for &area in &areas {
            blocks::take_in(world, area, &claims);
        }
        follow::follow(clients, world);
        world.wilderness.areas.stood = stood;
    }
    blocks::forget_old(world, Instant::now());
    super::guards::mind_guards(clients, world);
}

/// Each party's area: one some of them are in already, else a new one.
fn areas_for(world: &mut ServerWorld, parties: &[Party]) -> Vec<u32> {
    let areas = &mut world.wilderness.areas;
    let mut taken = BTreeSet::new();
    (parties.iter())
        .map(|party| {
            let had = party
                .areas
                .iter()
                .copied()
                .find(|area| !taken.contains(area));
            let area = had.unwrap_or_else(|| {
                areas.next += 1;
                areas.next
            });
            taken.insert(area);
            area
        })
        .collect()
}

/// The population of an area.
fn place(area: u32) -> (SiteId, u32) {
    (SiteId::Wilderness, area)
}

/// Whether two populations are of one map: all the wilderness's areas are.
pub(crate) fn one_map(a: (SiteId, u32), b: (SiteId, u32)) -> bool {
    a == b || a.0 == SiteId::Wilderness && b.0 == SiteId::Wilderness
}
