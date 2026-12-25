//! Oozes and slimes split when cut (Bestiary plan PR 15, owner 2026-12-13):
//! the one cut becomes the first half, a size smaller with 55% of the Health
//! it had left (`mob::split_size`, `mob::half_health`), and a copy of it the
//! second, on a free cell beside it, of the same band and doing the same.
//! The second half is never kept (`made::SPLIT_NUMBERS`); unloaded, the
//! first is whole again, as every mob is.

use shared::creature::Size;
use shared::id::Id;
use shared::mob::{half_health, kind_footing};
use shared::movement::{Step, mob_step_sized_by};
use shared::vitals::Points;

use super::made::{INN_NUMBERS, SPLIT_NUMBERS};
use super::{Mob, Population};

#[cfg(test)]
mod tests;

/// The eight ways round, straight ones first.
const ROUND: [(i64, i64); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (-1, 1),
    (1, -1),
    (-1, -1),
];

/// Splits mob `id` on `population` into two of size `half`, each with 55%
/// of its Health now. The new half's id, or `None` if there was no room
/// beside it: then it only shrinks to its half, its Health too, so a cut
/// never leaves it stronger. A half split off away from home is one more
/// its home level waits for (`Population::away`): the caller's to count.
pub(super) fn split(population: &mut Population, id: Id, half: Size, tick: u64) -> Option<Id> {
    let index = population.mobs.iter().position(|mob| mob.id == id)?;
    let one = &mut population.mobs[index];
    let limits = one.limits();
    let left = one.health(tick);
    let share = half_health(left);
    one.vitals.hurt(Points(left.0 - share.0), limits, tick, 0);
    one.own_size = Some(half);
    let one = one.clone();
    let cell = beside(population, &one)?;
    let number = (population.mobs.iter())
        .map(|mob| mob.number)
        .filter(|n| (SPLIT_NUMBERS..INN_NUMBERS).contains(n))
        .max()
        .map_or(SPLIT_NUMBERS, |n| n + 1);
    let mut other = Mob {
        id: crate::ids::new_id(),
        number,
        ..one
    };
    other.put(cell);
    let other_id = other.id;
    population.add_mob(other, tick);
    Some(other_id)
}

/// A free cell next to `mob` that a step of its own reaches (never through
/// a wall) and nobody stands on: the first of the eight ways round (`ROUND`) that does,
/// the same every time.
fn beside(population: &Population, mob: &Mob) -> Option<(i64, i64)> {
    let level = &population.level;
    let (size, footing) = (mob.size(), kind_footing(mob.kind));
    let taken = |cell: (i64, i64)| population.mobs.iter().any(|other| other.position == cell);
    ROUND.iter().find_map(|&(dx, dy)| {
        let step = Step::new(dx, dy)?;
        let (cell, _) = mob_step_sized_by(level, size, footing, mob.position, step)?;
        (!taken(cell)).then_some(cell)
    })
}
