//! The debug API's view of a mob's brain (`server.brain`): what it thinks as,
//! its personality and cunning, every input by name, its net's score for
//! each intention (or that the hand-written scores chose), and its options as
//! last scored.

use serde_json::{Value, json};
use shared::id::Id;

use super::super::Mob;
use super::super::think::Intention;
use super::{Brains, NAMES, Personality, SLOTS, cunning};
use crate::ServerWorld;

/// What `world` knows of the brain of its mob `id`, on any level in use.
pub(crate) fn brain_report(world: &ServerWorld, id: Id) -> Option<Value> {
    let tick = world.action_clock.ticks();
    let (place, mob) = (world.populations.0.iter()).find_map(|(place, population)| {
        Some((place, population.mobs.iter().find(|mob| mob.id == id)?))
    })?;
    Some(report(mob, *place, tick))
}

fn report(mob: &Mob, (site, level): (crate::storage::SiteId, u32), tick: u64) -> Value {
    let category = mob.think.category();
    let trained = category.is_some_and(|category| Brains::built_in().of(category).is_some());
    let personality: serde_json::Map<String, Value> = (Personality::of(mob.id).named().iter())
        .map(|&(name, value)| (name.to_string(), json!(value)))
        .collect();
    let thought = mob.think.thought;
    let inputs: Vec<Value> = thought.map_or_else(Vec::new, |thought| {
        (NAMES.iter().zip(thought.inputs.0))
            .map(|(name, value)| json!({ "name": name, "value": value }))
            .collect()
    });
    let outputs = thought.and_then(|thought| thought.outputs).map(|scores| {
        (SLOTS.iter().zip(scores))
            .map(|(&intention, score)| json!({ "intention": slot_name(intention), "score": score }))
            .collect::<Vec<_>>()
    });
    let options: Vec<Value> = (mob.scores.options.iter())
        .map(|option| {
            json!({
                "choice": option.choice.name(),
                "about": format!("{:?}", option.choice),
                "score": option.score,
                "chosen": mob.scores.chosen == Some(option.choice),
            })
        })
        .collect();
    json!({
        "id": mob.id,
        "kind": mob.kind,
        "site": site,
        "level": level,
        "category": category.map(|category| category.name()),
        "brain": if trained { "trained" } else { "hand-written" },
        "thinking": mob.think.describe(tick),
        "woken_by": mob.think.why().map(|why| why.name()),
        "personality": personality,
        "cunning": cunning(mob.id),
        "inputs": inputs,
        "outputs": outputs,
        "options": options,
        "fear": mob.scores.fear,
    })
}

/// An output's name: `Cast` scores every role.
fn slot_name(intention: Intention) -> String {
    match intention {
        Intention::Cast(_) => "Cast".into(),
        other => other.name(),
    }
}
