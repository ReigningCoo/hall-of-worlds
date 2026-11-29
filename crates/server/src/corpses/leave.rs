//! A killed animal leaving its corpse.

use shared::butchery::{Condition, Corpse};
use shared::livestock::{Carcass, stage_of};
use shared::protocol::CorpseLook;

use super::CorpseSave;
use crate::ServerWorld;
use crate::entities::Mob;
use crate::storage::SiteId;

/// A mob that has died on this level (`place`'s site, its own level
/// `here_index`, where its things fall too) leaves its corpse where it lay,
/// if it is an animal (`Carcass::of_kind`); people leave none.
pub(crate) fn leave(world: &mut ServerWorld, (site, here_index): (SiteId, u32), dead: &Mob) {
    let Some(animal) = Carcass::of_kind(dead.kind) else {
        return;
    };
    let minutes = world.minutes().max(0.0) as u64;
    let condition = Condition::of(&animal, dead.id, dead.gender, minutes);
    let corpse = Corpse::new(&animal, dead.id, dead.kind.def().weight, condition);
    let look = CorpseLook {
        id: dead.id,
        kind: dead.kind,
        gender: dead.gender,
        appearance: dead.appearance.clone(),
        stage: stage_of(dead.kind, dead.id, minutes),
        heading: dead.heading,
        at: dead.spot,
    };
    let died = crate::quests::unix_now().max(0) as u64;
    let level = world.site_mut(site).levels.entry(here_index).or_default();
    level
        .corpses
        .insert(dead.id, CorpseSave { corpse, look, died });
}
