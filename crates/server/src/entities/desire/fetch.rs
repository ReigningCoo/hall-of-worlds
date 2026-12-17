//! Fetch coins (companions plan PR 9): a pet told to fetch goes for bags
//! holding coins, as desire would, and takes every coin there to bring to
//! its owner (`companion::TrickState::fetched`, handed over beside them).
//! A hireling with its Coins toggle on (companions plan PR 12) does the
//! same out of a fight. Other companions take nothing for themselves.

use shared::behaviour::{BehaviourDef, Desire};
use shared::companion::Trick;
use shared::protocol::Busy;

use super::super::Mob;
use super::{Reached, ground_index};
use crate::ServerWorld;

/// What `mob` goes for on the ground: a companion coins if it fetches, else
/// nothing; any other mob its race's desires.
pub(super) fn desires_of(mob: &Mob, def: &BehaviourDef) -> Vec<Desire> {
    match mob.companion() {
        Some(tie) if tie.trick == Some(Trick::FetchCoins) && !tie.out => vec![Desire::Coins],
        Some(_) if mob.picks_up_coins() => vec![Desire::Coins],
        Some(_) => Vec::new(),
        None => def.desires.clone(),
    }
}

/// How keen it is: a fetching pet keen as can be, else its race's drive.
pub(super) fn drive_of(mob: &Mob, drive: u8) -> u8 {
    match mob.companion() {
        Some(_) => 100,
        None => drive,
    }
}

/// A fetching pet that reached its bag takes every coin in it, to bring.
/// Whether it was one (anything else takes as usual).
pub(super) fn fetch_one(world: &mut ServerWorld, &Reached { place, mob, at }: &Reached) -> bool {
    let fetching = (world.populations.0.get(&place))
        .and_then(|population| population.mobs.iter().find(|one| one.id == mob))
        .is_some_and(|one| {
            let fetches = one
                .companion()
                .is_some_and(|tie| tie.trick == Some(Trick::FetchCoins));
            fetches || one.picks_up_coins()
        });
    if !fetching {
        return false;
    }
    let level = world.site_mut(place.0).levels.entry(ground_index(place));
    let level = level.or_default();
    let mut coins = Vec::new();
    if let Some(pile) = level.ground.get_mut(&at) {
        let (taken, left): (Vec<_>, Vec<_>) =
            (pile.drain(..)).partition(|item| Desire::Coins.wants(item.kind));
        coins = taken;
        *pile = left;
        if pile.is_empty() {
            level.ground.remove(&at);
        }
    }
    let found = (world.populations.0.get_mut(&place))
        .and_then(|population| population.mobs.iter_mut().find(|one| one.id == mob));
    if let Some(tie) = found.and_then(|found| found.companion.as_mut()) {
        tie.tricks.fetched.extend(coins);
    }
    world.busy.push((mob, Busy::PickUp, Busy::PICK_UP_TICKS));
    true
}
