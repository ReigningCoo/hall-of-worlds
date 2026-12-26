//! Traps put on a site level the first time it is used (traps plan PR 3,
//! `shared::trap::place_traps`): on the ground, walls, doors and chests by
//! the kind of poi and who lives there, each safety's key given to one of its
//! mobs as door keys are (`doors/locks.rs`), found from the way in
//! (`doors/ways_in.rs`). Kept in its save from then on,
//! whoever comes first and from wherever, and never sent to a client until
//! known (PR 5: `known.rs`, `known_tell.rs`, `looked.rs`). Players disarm
//! and set their own (PR 6: `disarm.rs`, `set.rs`, `own.rs`). Arrows, fire,
//! nets, falls and gas (PR 8: `shots.rs`, `fire.rs`, `burst.rs`). None at The
//! Way Inn, in towns or in a Dev Area.

use std::collections::BTreeSet;

use shared::door::reach_without;
use shared::item::{Item, ItemKind};
use shared::item_form::ItemForm;
use shared::mob::Floor;
use shared::poi::Poi;
use shared::site::{Exit, MadeLevels, SiteLevel, StairsDirection};
use shared::trap::{Denizen, TrapGround, TrapSite, place_traps};

use super::doors::{key_holders, ways_in};
use crate::ServerWorld;
use crate::ids::new_id;
use crate::storage::{LevelSave, SiteId};

mod burst;
mod catches;
mod denizens;
mod dev;
#[cfg(any(test, feature = "debug-api"))]
mod dev_puzzle;
mod disarm;
mod fire;
mod go_off;
mod hit;
mod holds;
mod hunt;
mod in_play;
mod kept;
mod known;
mod known_parts;
mod known_tell;
mod looked;
mod mobs_on;
mod now;
mod opened;
mod own;
mod parts;
mod passing;
mod puzzles;
mod run;
mod safety;
mod set;
mod shots;
mod stepped;

pub(crate) use burst::Showing;
pub(crate) use denizens::{DenizenTraps, denizen_traps};
pub(crate) use dev::dev_traps;
#[cfg(feature = "debug-api")]
pub(crate) use dev::{DevTrap, put_dev_trap};
#[cfg(feature = "debug-api")]
pub(crate) use dev_puzzle::put_dev_puzzle;
pub(crate) use disarm::land_disarm;
pub(crate) use fire::kindle;
pub(crate) use go_off::{set_off, spring};
pub(crate) use hit::{TrapBody, TrapHit, hit_of};
pub(crate) use holds::struggle;
pub(crate) use in_play::{Burning, Due, Hold, Kindled, Reaching, TrapsInPlay, Victim};
pub(crate) use kept::{TrapPlace, trap_mut, traps_on};
pub(crate) use known_tell::{TrapsTold, keep_known_traps};
pub(crate) use now::{TrapNow, is_ready};
pub(crate) use opened::{opened, opened_by_mob};
pub(crate) use own::{expire_traps, remove_trap};
#[cfg(feature = "debug-api")]
pub(crate) use parts::parts_on;
pub(crate) use passing::stopped_on_the_way;
pub(crate) use run::run_traps;
pub(crate) use safety::{answer_trap, heat};
pub(crate) use set::{SetOrder, land_set};
use stepped::mob_stepped;
pub(crate) use stepped::{came_into, stepped};

/// Places level `index`'s traps, if that hasn't been done for it yet: after
/// its locks (`ensure_locks`), so a safety's key is never behind a locked
/// door. A site that can have puzzles (trap puzzles plan PR 3) has every
/// floor's placed at once the first time, then its puzzles across them.
pub(in crate::sites) fn ensure_traps(
    world: &mut ServerWorld,
    (id, poi, levels): (SiteId, &Poi, &MadeLevels),
    floor: Floor,
    site_level: &SiteLevel,
) {
    let index = floor.index;
    let placed = world.site(id).levels.get(&index);
    if placed.is_some_and(|level| level.traps.is_some()) {
        return;
    }
    let trap_site = match id {
        SiteId::Inn
        | SiteId::InnInstance(_)
        | SiteId::InnLower(_)
        | SiteId::InnRoom(_)
        | SiteId::DevArea(_)
        | SiteId::Saved(_) => {
            world.site_mut(id).levels.entry(index).or_default().traps = Some(Vec::new());
            return;
        }
        SiteId::Quest { .. } => TrapSite::QuestDungeon,
        _ => TrapSite::Poi(poi.kind),
    };
    if puzzles::whole_site(world, (id, trap_site), levels.site()) {
        return puzzles::place_site(world, (id, poi, levels), (trap_site, index), site_level);
    }
    place_level(world, (id, poi, trap_site), floor, site_level);
}

/// Places level `floor`'s traps as `trap_site`'s, its keys given to its
/// mobs. Whether kobolds live there.
fn place_level(
    world: &mut ServerWorld,
    (id, poi, site): (SiteId, &Poi, TrapSite),
    floor: Floor,
    site_level: &SiteLevel,
) -> bool {
    let index = floor.index;
    let level = &site_level.level;
    let stairs: Vec<(i64, i64)> = site_level.stairs.iter().map(|s| (s.x, s.y)).collect();
    let mut starts = stairs.clone();
    if index == 0 {
        starts.push(site_level.arrive(Exit::WorldMap));
    }
    // A quest's own dungeon's creatures are its own; its traps have no keys.
    let holders = match site {
        TrapSite::QuestDungeon => Vec::new(),
        TrapSite::Poi(_) => key_holders(world, poi, floor, site_level, &stairs),
    };
    let saved = world.site_mut(id).levels.entry(index).or_default();
    saved.traps = Some(Vec::new());
    let denizens: Vec<Denizen> = (holders.into_iter())
        .filter(|spawn| !saved.dead.contains(&spawn.number))
        .map(|spawn| Denizen {
            number: spawn.number,
            kind: spawn.kind,
            at: spawn.position,
        })
        .collect();
    let makers = (denizens.iter()).any(|d| d.kind == shared::creature::CreatureKind::Kobold);
    let locked = locked_doors(saved);
    let reach = reach_without(level, &starts, &locked);
    // Keys only where someone who has come no further than this level can go.
    let from_way_in = reach_without(level, &ways_in(floor, site_level), &locked);
    let has_below = (site_level.stairs.iter())
        .any(|s| s.direction == StairsDirection::Down && matches!(s.to, Exit::Level(_)));
    let ground = TrapGround {
        level,
        starts: &starts,
        reach: &reach,
        from_way_in: &from_way_in,
        has_below,
    };
    let placed = place_traps(poi.seed, (site, index), &ground, &denizens, &mut new_id);
    for (lock, holder) in placed.keys {
        let mut key = Item::new(new_id(), ItemKind::Key);
        key.form = Some(ItemForm::key(lock));
        let mob = *saved.mobs.entry(holder).or_insert_with(new_id);
        saved.records.entry(mob).or_default().carried.push(key);
    }
    saved.traps = Some(placed.traps);
    makers
}

/// A level's locked doors.
fn locked_doors(saved: &LevelSave) -> BTreeSet<(i64, i64)> {
    (saved.doors.iter())
        .filter(|(_, door)| door.is_locked())
        .map(|(&at, _)| at)
        .collect()
}

#[cfg(test)]
mod arrow_tests;
#[cfg(test)]
mod denizen_tests;
#[cfg(test)]
mod dev_tests;
#[cfg(test)]
mod effects_tests;
#[cfg(test)]
mod hunt_tests;
#[cfg(test)]
mod known_tests;
#[cfg(test)]
mod others_tests;
#[cfg(test)]
mod own_tests;
#[cfg(test)]
mod play_tests;
#[cfg(test)]
mod puzzle_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wild_tests;
