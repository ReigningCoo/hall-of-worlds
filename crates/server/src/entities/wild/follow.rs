//! What is under way between creatures of the wilderness as its live areas
//! change: spells, shots, lines and traps' holds are kept by the area they
//! are in, and go on in the one it is now.

use shared::id::Id;
use shared::spot::Spot;
use std::collections::BTreeMap;

use super::place;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// Where each mob of the wilderness is now, by its id.
pub(crate) type MobPlaces = BTreeMap<Id, (SiteId, u32)>;

/// Sets everything under way to the areas as they are now: a player's spell to
/// theirs, a mob's spell and whatever holds one to its own, and a shot to the
/// one holding the block it is over.
pub(super) fn follow(clients: &mut [Client], world: &mut ServerWorld) {
    let mobs: MobPlaces = (world.populations.0.iter())
        .filter(|(place, _)| place.0 == SiteId::Wilderness)
        .flat_map(|(&place, population)| population.mobs.iter().map(move |mob| (mob.id, place)))
        .collect();
    let wilderness = &world.wilderness;
    let over = |at: Spot| {
        let (x, y) = at.cell();
        let block = wilderness.wild.block_of(x, y);
        wilderness.areas.owner.get(&block).map(|&area| place(area))
    };
    for client in clients.iter_mut() {
        client.spell_follows();
        client.shots_follow(&mobs, over);
    }
    world.populations.2.follow(over);
    world.populations.4.follow(&mobs);
    world.traps.follow(&mobs);
}
