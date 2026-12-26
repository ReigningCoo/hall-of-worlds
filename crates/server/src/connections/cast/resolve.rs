//! A spell's next step resolving (`run.rs`'s pass): a where hitting what it
//! hits, or launching its missiles; an effect step landing on its targets,
//! paying for the spell if it is the first.

use shared::dungeon::Level;
use shared::protocol::CastNews;
use shared::spell::{
    Look, Step, Where, WhereStep, acts_on_place, beat_of, spell_cost, step_millis,
};

use super::super::Client;
use super::Cast;
use super::caster::Caster;
use super::creatures::Present;
use super::effects::{Landing, land};
use super::flight::{launch_missiles, missile_paths};
use super::pay::{fizzle, pay, practise};
use super::run::{finish_where, next_step};
use super::seen::{tell_landed, tell_where};
use super::step::{away_headings, effect_targets, landing_cells, pull_ends, where_step};
use crate::{ServerWorld, TICKS_PER_SECOND};

/// Resolves the cast's next step, ending the spell after its last or when
/// it fizzles: what to keep of it.
pub(super) fn run_step(
    clients: &mut [Client],
    world: &mut ServerWorld,
    caster: &Caster,
    (mut cast, missiles): (Cast, &mut u32),
    present: &Present,
) -> Option<Cast> {
    let tick = world.action_clock.ticks();
    let first = cast.next == 0;
    let step = cast.spell.steps[cast.next].clone();
    let beat = beat_of(&cast.spell, cast.next, cast.part);
    let news = CastNews::Beat(u8::try_from(beat).unwrap_or(u8::MAX));
    caster.tell_cast(clients, world, news);
    let effects = match &step {
        // Cast at an item, its wheres are passed over: all lands on the caster.
        Step::Where(_) if cast.item.is_some() => {
            if first && !pay(clients, world, caster, &cast, tick) {
                fizzle(clients, caster, cast.toward);
                return None;
            }
            return next_step(cast, tick);
        }
        Step::Where(place) => {
            return where_part(clients, world, caster, (cast, missiles), (place, present));
        }
        Step::Effects(effects) => effects,
    };
    if first && !pay(clients, world, caster, &cast, tick) {
        fizzle(clients, caster, cast.toward);
        return None;
    }
    let targets = effect_targets(&cast, present);
    let on = (targets.iter())
        .map(|&index| present.creatures[index].body.at)
        .collect();
    let look = Look::of_effects(effects);
    if cast.place.is_some() {
        tell_landed(clients, present, on, look);
    }
    let cost = spell_cost(&cast.spell, caster.skills());
    let mana_left = cost.milli().saturating_sub(cast.mana_back);
    let mut at = Landing {
        present,
        place: cast.place,
        index: caster.index,
        tick,
        cost,
        mana_left,
        away: away_headings(&cast, present, &targets, caster.heading),
        pull: pull_ends(&cast, present, &targets),
        item: cast.item,
        breath: None,
    };
    let cells = landing_cells(&cast, present);
    let skills = land(clients, caster, world, &mut at, effects, (&targets, &cells));
    cast.mana_back += mana_left - at.mana_left;
    if !skills.is_empty() {
        let skills = cast.forms.iter().copied().chain(skills);
        practise((clients, world), caster, skills, tick);
    }
    let after = step_millis(caster.skills()) * TICKS_PER_SECOND as u64 / 1000;
    next_step(cast, tick + after)
}

/// The cast's where now due (`Cast::part`) of `place`: what it hits, drawn
/// for everyone who sees it, or its missiles launched.
fn where_part(
    clients: &mut [Client],
    world: &mut ServerWorld,
    caster: &Caster,
    (mut cast, missiles): (Cast, &mut u32),
    (place, present): (&WhereStep, &Present),
) -> Option<Cast> {
    let tick = world.action_clock.ticks();
    let first = cast.next == 0;
    let heading = caster.heading;
    let part = place.parts().nth(cast.part)?;
    let level = level_for(clients, caster, present)?;
    if part.place != Where::Missile {
        let (aimed, looks) = where_step(&cast, place, present, level, heading);
        // A first step that hits nobody fizzles: nothing to see.
        let last = cast.part + 1 == place.len();
        let hit = (aimed.iter().chain(&cast.gathered)).any(|a| a.creature.is_some());
        let on_place = !aimed.is_empty() && acts_on_place(&cast.spell);
        if !first || !last || hit || on_place {
            cast.shown += looks.len();
            for shown in looks {
                tell_where(clients, present, shown);
            }
        }
        return finish_where(clients, world, caster, cast, aimed, tick);
    }
    let paths = missile_paths(&cast, (place, present, level), heading);
    if paths.is_empty() {
        // A first where aimed at nobody fizzles; a merged one with nothing
        // to start from ends its step.
        if cast.part == 0 {
            fizzle(clients, caster, cast.toward);
            return None;
        }
        return finish_where(clients, world, caster, cast, Vec::new(), tick);
    }
    let from = (caster.id, missiles);
    launch_missiles(clients, from, &mut cast, (paths, present), tick);
    Some(cast)
}

/// The level the caster is on, as the player casting sees it, or for a mob
/// as a player there sees it: none there, and the spell stops.
fn level_for<'a>(clients: &'a [Client], caster: &Caster, present: &Present) -> Option<&'a Level> {
    let seer = (caster.player()).or_else(|| present.players.iter().flatten().next().copied())?;
    clients[seer].visit.as_ref().map(|visit| visit.cells())
}
