//! Shoving a mob half a cell (a kick, `connections::kick`), and knocking one
//! back or pulling it in (a spell's Air, `spell::knocked_to`).

use shared::clearance::{Crowding, Other, check_segment_by, crowded_at};
use shared::id::Id;
use shared::movement::mob_can_stand_by;
use shared::spot::{HALF_SPAN, Spot};

use shared::facing::Heading;
use shared::spell::knocked_to_by;

use super::{Mob, Population};
use crate::ServerWorld;
use crate::storage::SiteId;

/// Where mob `target` on `place` would be shoved by someone at `from`: half a
/// cell straight away from them, if its circle can go there (`check_segment_by`)
/// without landing on another mob or on a World Gate (players are the
/// caller's to check).
pub(crate) fn shoved_to(
    world: &ServerWorld,
    place: (SiteId, u32),
    target: Id,
    from: Spot,
) -> Option<Spot> {
    let population = world.populations.0.get(&place)?;
    let mob = population.mobs.iter().find(|mob| mob.id == target)?;
    let apart = from.distance(mob.spot) as i64;
    if apart == 0 {
        return None;
    }
    let (dx, dy) = (mob.spot.x - from.x, mob.spot.y - from.y);
    let to = mob
        .spot
        .offset(dx * HALF_SPAN / apart, dy * HALF_SPAN / apart);
    let level = population.level();
    let (size, footing) = mob.mover();
    check_segment_by(level, size, footing, mob.spot, to)?;
    fits(population, mob, to)
}

/// Whether mob `mob` can stand at `to` on `population`'s level: footing by
/// its mover (a fish only in water), and not on another mob.
fn fits(population: &Population, mob: &Mob, to: Spot) -> Option<Spot> {
    let (x, y) = to.cell();
    if !mob_can_stand_by(population.level(), mob.mover().1, x, y) {
        return None;
    }
    let target = mob.id;
    let mobs = population.mobs.iter().filter(|other| other.id != target);
    let others: Vec<Other> = mobs
        .map(|other| Other {
            at: other.spot,
            size: other.size(),
            crowding: Crowding::Squeeze,
        })
        .collect();
    (!crowded_at(mob.size(), to, &others)).then_some(to)
}

/// Puts mob `target` on `place` at `to` (`shoved_to`).
pub(crate) fn shove(world: &mut ServerWorld, place: (SiteId, u32), target: Id, to: Spot) {
    let population = world.populations.0.get_mut(&place);
    let mob = population.and_then(|p| p.mobs.iter_mut().find(|mob| mob.id == target));
    if let Some(mob) = mob {
        mob.place(to);
    }
}

/// Knocks mob `target` on `place` `units` going `heading`, as far as walls
/// and its mover let it (`spell::knocked_to_by`: a fish only along the
/// water), unless that is on another mob. Whether it moved.
pub(crate) fn knock_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    target: Id,
    heading: Heading,
    units: u64,
) -> bool {
    let Some(population) = world.populations.0.get(&place) else {
        return false;
    };
    let Some(mob) = population.mobs.iter().find(|mob| mob.id == target) else {
        return false;
    };
    let (size, footing) = mob.mover();
    let to = knocked_to_by(population.level(), size, footing, mob.spot, heading, units);
    if to == mob.spot || fits(population, mob, to).is_none() {
        return false;
    }
    shove(world, place, target, to);
    true
}
