//! A mob struck by a shot or throw (ranged weapons plan PR 5): harmed through
//! its armour where it lands (`Fighter::shot_harm`), doubled on one caught
//! off guard (a sneak attack), as a blow would be; and what stays in it.

use shared::combat::{Critical, Fighter, Shot, ShotHit, critical_harm};
use shared::id::Id;
use shared::item::Item;
use shared::spot::Spot;

use super::gear::record_of;
use super::harmed::{Harmer, MobHit, harm_mob};
use crate::ServerWorld;
use crate::combat::luck;
use crate::storage::SiteId;

/// Who shot a mob, from where, and what arrived.
pub(crate) struct Shooter<'a> {
    pub id: Id,
    /// The shooter's cell, for the mob to turn to.
    pub position: (i64, i64),
    pub fighter: Fighter<'a>,
    pub shot: Shot,
    /// Where it was loosed from, for which side it lands on.
    pub from: Spot,
    /// A mob's race and band, if a mob shot it (PR 9); `None` for a player.
    pub member: Option<shared::behaviour::Member>,
}

/// A shot lands on `mob` on `place` (whose own level is `here_index`): what
/// it did, and whether armour took something off it (for breaking). `None`
/// if it is no longer there.
pub(crate) fn shoot_mob(
    world: &mut ServerWorld,
    (place, here_index): ((SiteId, u32), u32),
    mob: Id,
    by: Shooter,
    tick: u64,
) -> Option<(MobHit, bool)> {
    let population = world.populations.0.get(&place)?;
    let one = population.mobs.iter().find(|one| one.id == mob)?;
    let mut rng = luck(tick, by.id, mob);
    let where_it_is = (by.from, one.spot, one.heading);
    let ShotHit { hit, armour, fire } =
        (by.fighter).shot_harm(&by.shot, &one.defender(tick), where_it_is, &mut rng);
    // A sneak attack: a shot at one caught off guard.
    let critical = Critical::of_blow(one.off_guard());
    let harm = critical_harm(hit.harm, critical);
    let harm = shared::vitals::Points(harm.milli().saturating_add(fire.milli()));
    let harmer = Harmer {
        id: by.id,
        position: by.position,
        kind: by.fighter.kind,
        member: by.member,
        struck: hit.struck,
    };
    let mob_hit = harm_mob(world, (place, here_index), mob, harm, harmer, tick)?;
    Some((mob_hit, armour))
}

/// `item` (an arrow, a thrown knife) stays in `mob` on `place`, found with
/// what it carried when it dies (`gear::bury`). Given back if it isn't there.
pub(crate) fn lodge(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    item: Item,
) -> Option<Item> {
    let Some(one) = (world.populations.0.get(&place))
        .and_then(|population| population.mobs.iter().find(|one| one.id == mob))
    else {
        return Some(item);
    };
    let keep = (one.id, one.home_level, one.home);
    let site = one.kept_with(place.0);
    record_of(world, site, keep).carried.push(item);
    None
}
