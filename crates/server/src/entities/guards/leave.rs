//! Guards done with guarding: they walk into the gate and are gone, or are
//! gone at once where nobody sees them.

use std::collections::BTreeSet;

use shared::dungeon::Level;
use shared::movement::mob_can_stand;
use shared::spot::Spot;

use super::super::{Doing, Mob, cells_apart};
use super::near::{Near, gate_cell};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// How long one is seen standing in the gate before it is gone, in ticks.
const IN_THE_GATE: u64 = 10;
/// How often one walking there looks again for a way in, in ticks.
const LOOKS_AGAIN: u64 = 20;

/// Every guard about whose gate isn't the `broken` one, or near whom no one
/// is held back by dark gates, leaves; the others keep watch.
pub(super) fn see_off(clients: &[Client], world: &mut ServerWorld, broken: Option<u8>) {
    let tick = world.action_clock.ticks();
    let guarded: Vec<((SiteId, u32), i64)> = (world.populations.0.iter())
        .filter(|((site, _), _)| *site == SiteId::Wilderness)
        .filter_map(|(&place, here)| {
            let guard = here.mobs.iter().find(|mob| mob.guard.is_some())?;
            Some((place, guard.position.0))
        })
        .collect();
    for (place, x) in guarded {
        let near = Near::of(clients, place.1);
        let gates: [_; 8] = std::array::from_fn(|entrance| gate_cell(world, entrance as u8, x));
        let Some(population) = world.populations.0.get_mut(&place) else {
            continue;
        };
        let mut standing: BTreeSet<_> = population.mobs.iter().map(|mob| mob.position).collect();
        standing.extend(near.places());
        let (mut gone, mut woken) = (Vec::new(), Vec::new());
        for mob in &mut population.mobs {
            let Some(guard) = &mob.guard else {
                continue;
            };
            if near.held_back && broken == Some(guard.entrance) {
                if keep_watch(mob, tick) {
                    woken.push(mob.id);
                }
                continue;
            }
            let gate = gates[usize::from(guard.entrance) % gates.len()];
            let seen = near.see(&population.level, mob.position);
            match walk_in(mob, gate, seen, (&population.level, &standing), tick) {
                Step::Gone => gone.push(mob.id),
                Step::Woken => woken.push(mob.id),
                Step::OnItsWay => {}
            }
        }
        for id in gone {
            population.take_mob(id);
        }
        for id in woken {
            population.wake(id, tick);
        }
    }
}

/// One guarding: watches its own way while nothing is up. Whether it was
/// leaving, and turns back to its post.
fn keep_watch(mob: &mut Mob, tick: u64) -> bool {
    let calm = mob.doing == Doing::Idle && mob.wariness.is_unaware();
    let Some(guard) = &mut mob.guard else {
        return false;
    };
    if std::mem::take(&mut guard.leaving) {
        guard.gone_at = None;
        let post = guard.post;
        mob.walk_to(post, tick);
        return true;
    }
    if calm && mob.position == guard.post {
        mob.heading = guard.watches;
        guard.roused = false;
    }
    false
}

/// What became of one leaving this tick.
enum Step {
    Gone,
    Woken,
    OnItsWay,
}

/// One leaving, by the cell of its gate.
fn walk_in(
    mob: &mut Mob,
    gate: Option<(i64, i64)>,
    seen: bool,
    (level, standing): (&Level, &BTreeSet<(i64, i64)>),
    tick: u64,
) -> Step {
    let (Some(gate), Some(guard)) = (gate, &mut mob.guard) else {
        return Step::Gone;
    };
    if !seen || guard.gone_at.is_some_and(|at| tick >= at) {
        return Step::Gone;
    }
    if guard.gone_at.is_some() {
        return Step::OnItsWay;
    }
    let started = std::mem::replace(&mut guard.leaving, true);
    if cells_apart(mob.position, gate) <= 1 {
        guard.gone_at = Some(tick + IN_THE_GATE);
        mob.face(Spot::middle_of(gate));
        mob.put(gate);
        mob.doing = Doing::Idle;
        return Step::OnItsWay;
    }
    let walking = matches!(mob.doing, Doing::GoingHome { .. });
    if started && walking && !tick.is_multiple_of(LOOKS_AGAIN) {
        return Step::OnItsWay;
    }
    mob.target = None;
    mob.fight.pending = None;
    let at = mob.position;
    let beside = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (gate.0 + dx, gate.1 + dy)));
    let way_in = beside
        .filter(|&(x, y)| mob_can_stand(level, x, y) && !standing.contains(&(x, y)))
        .min_by_key(|cell| (cells_apart(at, *cell), *cell));
    if let Some(cell) = way_in {
        mob.walk_to(cell, tick);
    }
    Step::Woken
}
