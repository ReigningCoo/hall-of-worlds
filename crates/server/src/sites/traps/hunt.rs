//! Snare hunting (traps plan PR 10): each game hour a character's snare or
//! jaw trap set on the wilderness's own cells may catch small game living
//! there (`mob::small_game` by the land at its world map point), by the
//! Trapping it was set with and its quality (`SetTrap::catch_per_mille`), a
//! hashed roll the same for the trap and hour (`trap::caught`). A catch
//! spends the trap and leaves the animal held in its cell, alive for a real
//! day and then dead, for as long as the trap stays (`corpses::leave_caught`). Hours go by world time, so pausing stops them;
//! hours missed while the server was down are not caught up, and at most
//! `MOST_HOURS_AT_ONCE` are rolled in one tick.

use shared::facing::Heading;
use shared::mob::small_game;
use shared::trap::{
    CATCH_MINUTES, MOST_HOURS_AT_ONCE, OWN_TRAP_SECONDS, SetTrap, caught, game_grams,
};

use super::{TrapNow, TrapPlace, is_ready, trap_mut, traps_on};
use crate::ServerWorld;
use crate::corpses::leave_caught;
use crate::ids::new_id;
use crate::quests::unix_now;
use crate::storage::SiteId;

/// Where the wilderness keeps its own traps.
pub(crate) const WILD_TRAPS: TrapPlace = TrapPlace {
    site: SiteId::Wilderness,
    index: 0,
};

/// Every tick: the game hours since the last one, rolled for each hunting
/// trap in the wilderness.
pub(crate) fn hunt(world: &mut ServerWorld, now: TrapNow) {
    let hour = world.minutes().max(0.0) as u64 / CATCH_MINUTES;
    let Some(last) = world.traps.hunted_hour.replace(hour) else {
        return;
    };
    if hour <= last {
        return;
    }
    let hours = (last + 1).max(hour.saturating_sub(MOST_HOURS_AT_ONCE - 1))..=hour;
    let traps: Vec<SetTrap> = (traps_on(world, WILD_TRAPS).iter())
        .filter(|trap| trap.catch_per_mille() > 0)
        .cloned()
        .collect();
    for trap in traps {
        if !is_ready(world, &trap, now) {
            continue;
        }
        let (x, y) = trap.at.cell();
        let cell = (i64::from(x), i64::from(y));
        let point = world.wilderness.wild.point_of(cell.0, cell.1);
        let game = small_game(world.habitat_at(point), game_grams(trap.piece));
        let per_mille = trap.catch_per_mille();
        let Some(kind) = (hours.clone()).find_map(|h| caught(trap.id, h, per_mille, &game)) else {
            continue;
        };
        if let Some(kept) = trap_mut(world, WILD_TRAPS, trap.id) {
            kept.spent = true;
        }
        let place = (WILD_TRAPS.site, WILD_TRAPS.index);
        // It stays as long as the trap does.
        let until = (trap.expires).unwrap_or_else(|| unix_now().max(0) as u64 + OWN_TRAP_SECONDS);
        let caught = (new_id(), kind);
        leave_caught(world, place, caught, (cell, Heading::default()), until);
    }
}
