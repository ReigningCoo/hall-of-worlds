//! Once every client has had its turn: each spell's step that is due
//! resolves, a player's or a mob's (`mobs.rs`). What follows a where (its
//! merged wheres, the effects it carries) goes on in the same tick, so harm
//! and deaths come with the burst; after a missile step, as its missiles
//! land. Only after an effect step does the next wait, `spell::step_millis`
//! by the caster's Magic. The first step lands as the Mana is paid, or
//! fizzles (`pay.rs`).

use bevy::prelude::*;
use shared::protocol::{CastNews, ServerMessage};
use shared::spell::{Step, acts_on_place};
use shared::spot::Spot;

use super::super::Client;
use super::caster::Caster;
use super::creatures::{Present, present};
use super::flight::fly;
use super::pay::{fizzle, pay};
use super::resolve::run_step;
use super::spread::Spread;
use super::{Aimed, Cast};
use crate::{ServerWorld, ServerWorlds};

/// Resolves every step that is due, and flies every missile on, for every
/// client, then for every mob.
pub(in crate::connections) fn run_casts(clients: &mut [Client], worlds: &mut ServerWorlds) {
    for i in 0..clients.len() {
        let world = worlds.of(clients[i].world);
        let was = clients[i].casting.running.is_some();
        run_due(clients, i, world);
        if was && clients[i].casting.running.is_none() && !clients[i].gone {
            clients[i].link.send(&ServerMessage::CastEnded);
            clients[i].tell_cast(CastNews::Over);
        }
    }
    super::mobs::run_mob_casts(clients, worlds);
}

/// Resolves client `i`'s steps that are due on `world`, its world, or flies
/// its missiles on: everything due this tick, so a where's effects land with
/// it.
pub(in crate::connections) fn run_due(clients: &mut [Client], i: usize, world: &mut ServerWorld) {
    for _ in 0..PASSES {
        if !run_player_once(clients, i, world) {
            return;
        }
    }
}

/// More than any spell's wheres and steps: each pass resolves a where or a
/// step, and a spell has at most `MAX_STEPS` × `MAX_WHERES` of them.
pub(super) const PASSES: usize = shared::spell::MAX_STEPS * (shared::spell::MAX_WHERES + 1);

/// Whether `cast` has something to do at `tick`: missiles flying, or a step
/// due.
pub(super) fn is_due(cast: &Cast, tick: u64) -> bool {
    !cast.flying.is_empty() || cast.due <= tick
}

/// One pass of `run_due`. Whether something more may be due this tick.
fn run_player_once(clients: &mut [Client], i: usize, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let due = (clients[i].casting.running.as_ref()).is_some_and(|cast| is_due(cast, tick));
    if clients[i].gone || !due {
        return false;
    }
    let Some(cast) = clients[i].casting.running.take() else {
        return false;
    };
    let caster = Caster::of_player(clients, i);
    let mut missiles = clients[i].casting.missiles;
    let (kept, more) = pass(clients, world, &caster, (cast, &mut missiles));
    clients[i].casting.missiles = missiles;
    clients[i].casting.running = kept;
    more
}

/// One pass for a cast taken out of its keeping, which is due: what to keep
/// of it, and whether something more may be due this tick. `missiles`
/// numbers the caster's next missile.
pub(super) fn pass(
    clients: &mut [Client],
    world: &mut ServerWorld,
    caster_given: &Caster,
    (mut cast, missiles): (Cast, &mut u32),
) -> (Option<Cast>, bool) {
    let caster = caster_given;
    let tick = world.action_clock.ticks();
    let Some(present) = present(clients, caster, world, cast.place) else {
        debug!("A spell stopped: its caster left the level");
        return (None, false);
    };
    cast.centre = cast.centre.or_else(|| aimed_at(&cast, &present));
    if !cast.flying.is_empty() {
        let Some(aimed) = fly(clients, &mut cast, &present, tick) else {
            return (Some(cast), false);
        };
        // The next step starts as the last missile lands.
        return (
            finish_where(clients, world, caster, cast, aimed, tick),
            true,
        );
    }
    let first = cast.next == 0 && cast.part == 0;
    let turned = first.then(|| caster.turned(world, (cast.toward, &present)));
    let caster = turned.flatten();
    let caster = caster.as_ref().unwrap_or(caster_given);
    let kept = run_step(clients, world, caster, (cast, missiles), &present);
    // A missile just launched flies from the next tick.
    let more = kept.as_ref().is_some_and(|cast| cast.flying.is_empty());
    (kept, more)
}

/// Where a spell is aimed: at the caster by the Self filter, else at their
/// target, if here.
fn aimed_at(cast: &Cast, present: &Present) -> Option<Spot> {
    let on_self = (cast.spell.first_where()).is_some_and(|step| step.filters.caster);
    let index = if on_self {
        Some(0)
    } else {
        cast.toward.and_then(|id| present.index_of(id))
    };
    index.map(|index| present.creatures[index].body.at)
}

/// A where has hit `aimed`. A merged where follows from those hits on the
/// same tick; after a step's last where, everything its wheres hit is the
/// next step's targets, due at once, as many as `Spread` keeps. A first step
/// that hit nobody, or without the Mana as it lands, fizzles; a later one
/// that hit nothing at all, not even a spot (a Point finding nobody), ends
/// the spell. What to keep of the cast.
pub(super) fn finish_where(
    clients: &mut [Client],
    world: &mut ServerWorld,
    caster: &Caster,
    mut cast: Cast,
    aimed: Vec<Aimed>,
    tick: u64,
) -> Option<Cast> {
    let Some(Step::Where(step)) = cast.spell.steps.get(cast.next) else {
        return None;
    };
    let wheres = step.len();
    let form = step.parts().nth(cast.part).map(|part| part.place.skill());
    cast.forms.extend(form);
    let first_hit = aimed.first().map(|hit| hit.at);
    cast.centre = cast.centre.or(first_hit);
    let mut all = Spread::new(cast.centre);
    all.extend(std::mem::take(&mut cast.gathered));
    all.extend(aimed.iter().copied());
    cast.gathered = all.done();
    if cast.part + 1 < wheres && !aimed.is_empty() {
        // The step's next where leads on from these hits.
        cast.part += 1;
        cast.aimed = aimed;
        cast.due = tick;
        return Some(cast);
    }
    let all = std::mem::take(&mut cast.gathered);
    cast.part = 0;
    let first = cast.next == 0;
    // Nobody hit is a fizzle, unless the spell does something to the place.
    let landed = all.iter().any(|aimed| aimed.creature.is_some())
        || (!all.is_empty() && acts_on_place(&cast.spell));
    if first && (!landed || !pay(clients, world, caster, &cast, tick)) {
        fizzle(clients, caster, cast.toward);
        return None;
    }
    // No hits would mean the caster (`Cast::aimed`), whom it wasn't cast on.
    if all.is_empty() {
        debug!("A spell ended: its where found nobody");
        return None;
    }
    cast.aimed = all;
    next_step(cast, tick)
}

/// On to the next step, due at `due`, if there is one.
pub(super) fn next_step(mut cast: Cast, due: u64) -> Option<Cast> {
    cast.next += 1;
    cast.shown = 0;
    (cast.next < cast.spell.steps.len()).then(|| {
        cast.due = due;
        cast
    })
}
