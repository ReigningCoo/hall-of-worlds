//! Desire (mob behaviour plan PR 9) and looting (mob combat abilities plan
//! PR 7): a mob goes for things it wants lying on the ground, a body's
//! things among them (`corpses`: they lie as a bag at its place), one thing
//! a time (`take_up`). Food and coins by their kind (`BehaviourDef::desires`),
//! carried; weapons, armour, potions and ammunition only when worth it to
//! it against what it has (`worth`, `Have`), taken into its gear to use
//! (`into_gear`). Going for a bag is one more choice for its scorer
//! (`choice::Choice::Take`), scored by its desire drive less the cells to
//! walk, so seeing an enemy or a friend usually wins; in a fight only a
//! potion to drink now (`urgent`). Companions take nothing for themselves:
//! a pet told to fetch coins goes for coins only, for its owner (`fetch`).

mod armour;
mod bully;
mod fetch;
mod have;
mod into_gear;
mod scavenge;
mod take_up;
mod urgent;
mod weapon;
mod worth;

use std::collections::BTreeMap;

use shared::behaviour::{BehaviourDef, Desire};
use shared::dungeon::Level;
use shared::grimoire::Grimoire;
use shared::ground::in_reach;
use shared::item::Item;
use shared::spot::Spot;

pub(in crate::entities) use have::Have;
pub(in crate::entities) use into_gear::into_gear;
pub(in crate::entities) use take_up::take_up;
pub(in crate::entities) use urgent::urgent_option;
pub(in crate::entities) use worth::worth_to_companion;

use super::choice::{Choice, Scored};
use super::curious::{FURTHEST_FROM_HOME, WALK_WITHIN, sees_cell};
use super::doubling_back::walk_towards;
use super::{Doing, Maps, Mob, THINKING_COST, Taken, cells_apart};
use crate::ServerWorld;
use crate::storage::SiteId;

/// How long a bag it couldn't get to is passed over: 60 seconds.
pub(super) const PASS_OVER: u64 = 1200;
/// How far from any mob of its level a bag is worth telling them of, in cells.
const NOTICED_WITHIN: i64 = 48;

/// A bag on the ground (or a body, to scavengers), which desires it holds something of a kind for
/// (bits by `Desire::ALL`), and what in it might go into a mob's gear, to be
/// judged by each mob (`worth`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Lying {
    pub at: Spot,
    pub holds: u8,
    pub items: Vec<Item>,
    /// An animal's body with meat on it rather than a bag: food only for
    /// races that scavenge (`scavenge`).
    pub body: bool,
}

/// The bags near mobs on each level in use.
pub(super) type LyingBy = BTreeMap<(SiteId, u32), Vec<Lying>>;

/// The bits of these desires.
pub(super) fn bits(desires: &[Desire]) -> u8 {
    (Desire::ALL.iter().enumerate())
        .filter(|(_, desire)| desires.contains(desire))
        .fold(0, |bits, (bit, _)| bits | 1 << bit)
}

/// What a bag holds for which desires.
pub(super) fn holds(items: &[Item]) -> u8 {
    let mut found = 0;
    for (bit, desire) in Desire::ALL.iter().enumerate() {
        if items.iter().any(|item| desire.wants(item.kind)) {
            found |= 1 << bit;
        }
    }
    found
}

/// What among `items` is of a kind that could go into a mob's gear.
fn for_gear(items: &[Item]) -> Vec<Item> {
    let gear = |item: &&Item| {
        (Desire::ALL.iter()).any(|desire| desire.for_gear() && desire.wants(item.kind))
    };
    items.iter().filter(gear).cloned().collect()
}

/// The ground level a place's mobs stand on: the wilderness's areas all share
/// its one level.
pub(super) fn ground_index((site, index): (SiteId, u32)) -> u32 {
    match site {
        SiteId::Wilderness => 0,
        _ => index,
    }
}

/// The bags holding anything wanted near the mobs of every level in use.
pub(super) fn lying_by_place(world: &mut ServerWorld) -> LyingBy {
    let mut lying = LyingBy::new();
    let places: Vec<(SiteId, u32)> = world.populations.0.keys().copied().collect();
    for place in places {
        let mobs: Vec<(i64, i64)> = (world.populations.0[&place].mobs.iter())
            .map(|mob| mob.position)
            .collect();
        let Some(level) = world.site(place.0).levels.get(&ground_index(place)) else {
            continue;
        };
        let Some(about) = cells_about(&mobs) else {
            continue;
        };
        let near = (level.ground.within(about))
            .filter(|(at, _)| {
                (mobs.iter()).any(|&mob| cells_apart(mob, at.cell()) <= NOTICED_WITHIN)
            })
            .map(|(&at, items)| Lying {
                at,
                holds: holds(items),
                items: for_gear(items),
                body: false,
            })
            .filter(|bag| bag.holds != 0);
        let mut near: Vec<Lying> = near.collect();
        let noticed =
            |at: Spot| (mobs.iter()).any(|&mob| cells_apart(mob, at.cell()) <= NOTICED_WITHIN);
        near.extend(scavenge::bodies(&level.corpses, noticed));
        if !near.is_empty() {
            lying.insert(place, near);
        }
    }
    lying
}

/// The cells `NOTICED_WITHIN` of all these, as `(min_x, min_y, width, height)`:
/// every bag any of them could be told of is in them. `None` for nobody.
fn cells_about(mobs: &[(i64, i64)]) -> Option<(i64, i64, i64, i64)> {
    let xs = || mobs.iter().map(|at| at.0);
    let ys = || mobs.iter().map(|at| at.1);
    let (min_x, min_y) = (xs().min()? - NOTICED_WITHIN, ys().min()? - NOTICED_WITHIN);
    let (max_x, max_y) = (xs().max()? + NOTICED_WITHIN, ys().max()? + NOTICED_WITHIN);
    Some((min_x, min_y, max_x - min_x + 1, max_y - min_y + 1))
}

/// Going for a bag scores 20 to 70 by its desire drive, one less for every
/// cell to walk.
pub(super) fn take_score(desire: u8, apart: i64) -> i32 {
    20 + i32::from(desire.min(100)) / 2 - apart as i32
}

/// Whether it is free to go for something: at rest, wandering, on its way
/// home, looking into a noise, or going for something already.
fn free_to_take(mob: &Mob) -> bool {
    !mob.penned
        && !mob.peaceful()
        && !mob.is_guard()
        && matches!(
            mob.doing,
            Doing::Idle
                | Doing::Settling { .. }
                | Doing::GoingHome { .. }
                | Doing::Investigating { .. }
                | Doing::Taking { .. }
        )
}

/// Going for the nearest bag it can see holding something it wants (food
/// or coins, or gear worth it to it), not too far from home, nor by an open
/// fire if it fears fire, nor one it lately couldn't get to or found
/// nothing in; `None` if there is none or it isn't free to.
pub(super) fn take_option(
    mob: &Mob,
    level: &Level,
    (lying, fires): (&[Lying], &[(i64, i64)]),
    (def, grimoire): (&BehaviourDef, &Grimoire),
    tick: u64,
) -> Option<Scored> {
    let desires = fetch::desires_of(mob, def);
    let wants = bits(&desires);
    if wants == 0 || !free_to_take(mob) {
        return None;
    }
    let passed =
        |at: Spot| matches!(mob.passed_over, Some((bag, until)) if bag == at && tick < until);
    let fire = |at: Spot| def.fears_fire && super::choice::near_fire(fires, at.cell());
    let mut near: Vec<&Lying> = (lying.iter())
        .filter(|bag| bag.holds & wants != 0)
        .filter(|bag| scavenge::may_go_for(bag, def.scavenges))
        .filter(|bag| cells_apart(mob.home, bag.at.cell()) <= FURTHEST_FROM_HOME)
        .filter(|bag| !passed(bag.at) && !fire(bag.at))
        .filter(|bag| sees_cell(mob, level, bag.at.cell()))
        .collect();
    near.sort_by_key(|bag| (mob.spot.distance_squared(bag.at), bag.at));
    let plain: Vec<Desire> = (desires.iter().copied())
        .filter(|desire| !desire.for_gear())
        .collect();
    let gear: Vec<Desire> = (desires.iter().copied())
        .filter(|desire| desire.for_gear())
        .collect();
    let have = Have::of(mob, grimoire);
    let worth = |bag: &&&Lying| {
        bag.holds & bits(&plain) != 0
            || (bag.items.iter()).any(|item| worth::wanted_for(&have, &gear, item).is_some())
    };
    let bag = near.iter().find(worth)?;
    let desire = fetch::drive_of(mob, def.drives.desire);
    let score = take_score(desire, cells_apart(mob.position, bag.at.cell()));
    (score > 0).then_some(Scored {
        choice: Choice::Take(bag.at),
        score,
    })
}

/// A turn of a mob `Taking` (`moves::act`): walking to the bag until in
/// reach of it (`reached` then takes), giving up when it can't get there or
/// takes too long. What it cost.
pub(super) fn go_take(
    mob: &mut Mob,
    level: &Level,
    maps: &mut Maps,
    tick: u64,
    taken: &Taken,
) -> u32 {
    let Doing::Taking { at, since } = mob.doing else {
        return THINKING_COST;
    };
    if in_reach(mob.size(), mob.spot, at) {
        return THINKING_COST;
    }
    if tick.saturating_sub(since) > WALK_WITHIN {
        give_up(mob, at, tick);
        return THINKING_COST;
    }
    walk_towards(mob, level, maps, at.cell(), taken).unwrap_or_else(|| {
        give_up(mob, at, tick);
        THINKING_COST
    })
}

fn give_up(mob: &mut Mob, at: Spot, tick: u64) {
    mob.passed_over = Some((at, tick + PASS_OVER));
    mob.doing = Doing::GoingHome { since: tick };
}

/// A mob that has come within reach of a bag it was going for, to take from
/// once every level has had its turn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reached {
    pub place: (SiteId, u32),
    pub mob: shared::id::Id,
    pub at: Spot,
}

/// After its turn: a mob `Taking` within reach of its bag will take from it,
/// and then heads home (where, still wanting, it may come back for more).
pub(super) fn reached(mob: &mut Mob, place: (SiteId, u32), tick: u64, all: &mut Vec<Reached>) {
    if let Doing::Taking { at, .. } = mob.doing
        && in_reach(mob.size(), mob.spot, at)
    {
        all.push(Reached {
            place,
            mob: mob.id,
            at,
        });
        mob.doing = Doing::GoingHome { since: tick };
    }
}

#[cfg(test)]
mod fetch_tests;
#[cfg(test)]
mod loot_tests;
#[cfg(test)]
mod scavenge_tests;
#[cfg(test)]
mod tests;
