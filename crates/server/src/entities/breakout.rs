//! Breaking out of a corner (mob combat abilities plan PR 2; owner,
//! 2026-12-12: every mob). A fleeing mob cornered (`cornered`) next to
//! someone it is unfriendly to may turn on them, by a roll on its courage and
//! how hurt it is: a few blows (`fight`), then a dash past them to a free
//! cell beyond, then fleeing again. Otherwise it keeps to fleeing, a timid one
//! striking once as before (`timid`).

use shared::dungeon::Level;
use shared::movement::mob_can_stand;
use shared::rng::Seed;
use shared::sheet::Feeling;

use super::choice::hurt;
use super::cornered::is_cornered;
use super::doubling_back::walk_towards;
use super::nearest_free::nearest_free;
use super::{Doing, Maps, Mob, Spot, THINKING_COST, Taken, cells_apart};

/// It never breaks out more surely than this, in percent a turn cornered.
const MOST_CHANCE: i32 = 80;
/// Nor less.
const LEAST_CHANCE: i32 = 5;
/// How far beyond its foe it dashes, in cells.
const DASH_PAST: i64 = 2;

/// The chance, in percent, a mob of this `courage` and `hurt` (0 to 100 of
/// its Health lost) breaks out on a turn cornered: braver, and more
/// desperate the more hurt.
pub(super) fn chance(courage: u8, hurt: i32) -> i32 {
    let brave = i32::from(courage.min(100)) / 2;
    (brave + hurt.clamp(0, 100) / 3).clamp(LEAST_CHANCE, MOST_CHANCE)
}

/// How many blows a mob of this `courage` makes breaking out: 2 to 4.
pub(super) fn blows(courage: u8) -> u8 {
    2 + courage.min(100) / 50
}

/// A mob fleeing from `threat` turns to break out, if it is cornered next
/// to them, unfriendly to them, and its roll for this `tick` comes up.
pub(super) fn try_breakout(
    mob: &mut Mob,
    level: &Level,
    threat: &Spot,
    (taken, tick): (&Taken, u64),
) -> bool {
    let courage = mob.ways.courage;
    let cornered = cells_apart(mob.position, threat.position) <= 1
        && mob.feeling_towards(threat) == Feeling::Unfriendly
        && is_cornered(mob, level, threat.position, taken);
    if !cornered || roll(mob, tick) >= chance(courage, hurt(mob, tick)) {
        return false;
    }
    mob.doing = Doing::Breakout {
        from: threat.id,
        blows: blows(courage),
        past: None,
    };
    true
}

/// A roll 0 to 99, different for each mob and moment.
fn roll(mob: &Mob, tick: u64) -> i32 {
    let (high, low) = mob.id.0.as_u64_pair();
    let seed = Seed::new(high ^ low.rotate_left(17));
    (seed.at(&[tick as i64, mob.position.0, mob.position.1, 0x0b]) % 100) as i32
}

/// A blow begun breaking out, at someone at `foe`: one fewer left, and with
/// none left the dash past them, or fleeing if there is nowhere to go.
pub(super) fn struck(mob: &mut Mob, level: &Level, foe: (i64, i64), taken: &Taken) {
    let Doing::Breakout { from, blows, .. } = mob.doing else {
        return;
    };
    let blows = blows.saturating_sub(1);
    mob.doing = match (blows, dash_to(level, mob.position, foe, taken)) {
        (0, None) => Doing::Fleeing { from, struck: true },
        (0, past) => Doing::Breakout { from, blows, past },
        _ => Doing::Breakout {
            from,
            blows,
            past: None,
        },
    };
}

/// Where a mob at `me` dashes past someone at `foe`: `DASH_PAST` cells beyond
/// them, or the nearest free cell to that further from `me` than they are.
pub(super) fn dash_to(
    level: &Level,
    me: (i64, i64),
    foe: (i64, i64),
    taken: &Taken,
) -> Option<(i64, i64)> {
    let way = ((foe.0 - me.0).signum(), (foe.1 - me.1).signum());
    let beyond = (foe.0 + way.0 * DASH_PAST, foe.1 + way.1 * DASH_PAST);
    let free = |cell: (i64, i64)| mob_can_stand(level, cell.0, cell.1) && !taken.contains(&cell);
    if free(beyond) {
        return Some(beyond);
    }
    let past = |cell: (i64, i64)| cells_apart(cell, me) > cells_apart(foe, me);
    nearest_free(level, beyond, |cell| taken.contains(&cell) || !past(cell))
}

/// The turn of a mob breaking out, outside its blows (`fight`): dashing to
/// the cell past its foe, or back to fleeing once there, stuck, out of sight
/// of them, or no longer next to them with blows left.
pub(super) fn break_out(
    mob: &mut Mob,
    level: &Level,
    spots: &[Spot],
    maps: &mut Maps,
    taken: &Taken,
) -> u32 {
    let Doing::Breakout { from, past, .. } = mob.doing else {
        return THINKING_COST;
    };
    let flee = Doing::Fleeing {
        from,
        struck: false,
    };
    let seen = spots.iter().find(|spot| spot.id == from);
    let near = seen.is_some_and(|spot| cells_apart(mob.position, spot.position) <= 1);
    let Some(goal) = past.filter(|_| seen.is_some()) else {
        if !near {
            mob.doing = flee;
        }
        return THINKING_COST;
    };
    if mob.position == goal {
        mob.doing = flee;
        return THINKING_COST;
    }
    walk_towards(mob, level, maps, goal, taken).unwrap_or_else(|| {
        mob.doing = flee;
        THINKING_COST
    })
}

#[cfg(test)]
mod tests;
