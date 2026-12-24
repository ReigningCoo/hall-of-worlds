//! Bullying over food (mute swans, owner 2026-12-23): one that has just taken
//! some may peck at the neck of another of its kind close by, who steps back
//! from it. For show: nothing lands, nobody is harmed or angered, and no
//! fight comes of it.

use shared::ability::Ability;
use shared::behaviour::{Behaviours, Desire};
use shared::id::Id;

use super::super::{Acted, Doing, cells_apart};
use super::Reached;
use crate::ServerWorld;

/// Marks these hashes as being for pecks.
const PURPOSE: i64 = 0x7065_636b;
/// How close another must be to be pecked, in cells.
const WITHIN: i64 = 2;
/// How many meals out of 100 with another so close end in a peck.
const PERCENT: u64 = 60;
/// How many steps the pecked one goes back.
const BACK_STEPS: u8 = 2;
/// How long the peck takes to reach out and to draw back, in ticks.
const LANDS_IN: u32 = 8;
const READY_IN: u32 = 20;

/// `one`'s mob, having just fed at `tick`, may peck another by it.
pub(super) fn bully(world: &mut ServerWorld, one: &Reached, behaviours: &Behaviours, tick: u64) {
    let Some(population) = world.populations.0.get_mut(&one.place) else {
        return;
    };
    let Some(bully) = population.mobs.iter().find(|mob| mob.id == one.mob) else {
        return;
    };
    let def = behaviours.of(bully.kind);
    if !def.bullies || !def.desires.contains(&Desire::Food) || !pecks(bully.id, tick) {
        return;
    }
    let (kind, at, spot) = (bully.kind, bully.position, bully.spot);
    let near = (population.mobs.iter_mut())
        .filter(|mob| mob.id != one.mob && mob.kind == kind && !mob.still)
        .filter(|mob| mob.companion().is_none() && at_ease(mob.doing))
        .filter(|mob| cells_apart(mob.position, at) <= WITHIN)
        .min_by_key(|mob| (mob.spot.distance_squared(spot), mob.id));
    let Some(other) = near else {
        return;
    };
    let (target, toward) = (other.id, other.spot);
    let at_rest = other.doing == Doing::Idle;
    other.doing = Doing::Shying {
        from: at,
        steps_left: BACK_STEPS,
    };
    if at_rest {
        let due = other.next_due(tick);
        population.due.insert((due, target));
    }
    if let Some(bully) = population.mobs.iter_mut().find(|mob| mob.id == one.mob) {
        bully.face(toward);
    }
    world.acted.push(Acted {
        who: one.mob,
        ability: Ability::Attack,
        target: Some(target),
        lands_in: LANDS_IN,
        ready_in: READY_IN,
        cancelled: false,
        told: None,
    });
}

/// Whether this meal ends in a peck, by the mob and the moment.
fn pecks(id: Id, tick: u64) -> bool {
    id.seed().at(&[PURPOSE, tick as i64]) % 100 < PERCENT
}

/// Whether one doing this may be pecked: about nothing pressing.
fn at_ease(doing: Doing) -> bool {
    matches!(
        doing,
        Doing::Idle | Doing::Settling { .. } | Doing::GoingHome { .. } | Doing::Taking { .. }
    )
}

#[cfg(test)]
mod tests;
