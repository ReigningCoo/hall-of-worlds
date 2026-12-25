//! What companions carry and wear decays by the same clocks as their owner's
//! pack, while they play (owner): food and all else that decays, yeast,
//! resting food and casks (`connections/playtime.rs`), a minute at a time,
//! wherever each companion is.

use shared::id::Id;
use shared::item::{Inventory, Item};

use crate::ServerWorld;
use crate::connections::Client;

/// Lets `secs` of playtime pass, now being `now` (seconds since 1970), for
/// everything the client's companions have. What rots off a stack with no
/// room beside it is dropped at their owner's feet, or thrown away by one
/// kept or waiting at The Way Inn.
pub(crate) fn age_gear(client: &mut Client, world: &mut ServerWorld, secs: u32, now: u64) {
    let tick = world.action_clock.ticks();
    let mut dropped = Vec::new();
    for kept in &mut client.companions.kept {
        let who = kept.save.companion.id;
        let resting = kept.save.at_inn || kept.save.waiting;
        let mut off = Vec::new();
        let mut age = |gear: &mut Inventory| pass(gear, (secs, now), &mut off);
        let aged = match kept.held.as_mut() {
            Some(held) => held.age_gear(tick, &mut age),
            None => world.age_companion_gear(who, tick, &mut age),
        };
        match (aged, &mut kept.save.gear) {
            (Some(gear), saved) => *saved = Some(gear),
            // On no level: what is saved is all there is of it.
            (None, Some(gear)) => {
                age(gear);
            }
            (None, None) => continue,
        }
        client.unsaved = true;
        if !resting {
            dropped.extend(off);
        }
    }
    drop_rotted(client, world, dropped);
}

/// `gear` lets the time pass as `Client::age_yeast` does for its player's:
/// whether anything of it is seen to change, what rotted off with no room
/// added to `off`.
fn pass(gear: &mut Inventory, (secs, now): (u32, u64), off: &mut Vec<Item>) -> bool {
    let yeast = gear.age_yeast(secs, now).seen();
    let rested = gear.rest_food(secs, now).seen();
    let decayed = gear.decay(secs, now);
    let casks = gear.age_casks(secs, now).seen;
    let seen = yeast || rested || casks || decayed.seen();
    off.extend(decayed.rotted_items());
    seen
}

fn drop_rotted(client: &mut Client, world: &mut ServerWorld, rotted: Vec<Item>) {
    for item in rotted {
        crate::ground::put_down(client, world, item);
        client.ground_told.again = true;
    }
}
