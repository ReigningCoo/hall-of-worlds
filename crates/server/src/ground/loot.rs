//! A knocked-out hireling's gear on the ground for its owner (companions plan
//! PR 13: `companions::loot_here`): taking from it lifts the thing out of the
//! hireling's gear onto the ground where it lies, just for the action, so
//! every way of taking works as on any bag; what is left of it goes back into
//! its gear, and what was taken costs its morale (`companions::gear_taken`).

use shared::id::Id;

use super::bags::{lay_at, level_mut, take_up};
use crate::ServerWorld;
use crate::companions::copper_worth;
use crate::connections::Client;
use crate::storage::SiteId;

/// Something lifted out of a hireling's gear for an action.
pub(super) struct Lifted {
    who: Id,
    place: (SiteId, u32),
    worth: u64,
}

/// Lifts `item` out of the gear of the client's knocked-out hireling in
/// reach, onto the ground where it lies: `None` if it isn't such gear.
pub(super) fn lift(client: &Client, world: &mut ServerWorld, item: Id) -> Option<Lifted> {
    let place = client.visit.as_ref()?.population();
    let loot = crate::companions::loot_here(client, world);
    let (who, at, taken) = loot.into_iter().find_map(|loot| {
        let taken = world.take_from_companion(place, loot.who, item)?;
        Some((loot.who, loot.at, taken))
    })?;
    let worth = copper_worth(&taken);
    let Some(level) = level_mut(world, client) else {
        // Not where it can lie: straight back.
        let _ = world.put_back_on_companion(place, who, taken);
        return None;
    };
    lay_at(&mut level.ground, at, [taken]);
    Some(Lifted { who, place, worth })
}

/// After the action: what is left of `item` back into the hireling's gear
/// (on the ground if there is no room), and its morale lowered by what was
/// taken if the action was `done`. `false` if the client has gone.
pub(super) fn settle(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Id,
    lifted: Lifted,
    done: bool,
) -> bool {
    let rest = take_up(client, world, item);
    let left = rest.as_ref().map_or(0, copper_worth);
    if let Some(rest) = rest
        && let Err(rest) = world.put_back_on_companion(lifted.place, lifted.who, rest)
    {
        crate::ground::put_down(client, world, rest);
    }
    let taken = lifted.worth.saturating_sub(left);
    if !done || taken == 0 {
        return true;
    }
    crate::companions::gear_taken(client, world, lifted.who, taken)
}
