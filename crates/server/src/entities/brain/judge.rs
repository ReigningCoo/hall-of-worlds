//! A mob's brain at one think: its inputs gathered, run through its
//! category's net if there is one, and kept for the debug view (`Thought`).

use shared::grimoire::MobMagic;

use super::super::Mob;
use super::super::think::{Around, Category};
use super::hive::Hives;
use super::inputs::{Inputs, Reading};
use super::outputs::{Judged, OUTPUTS};
use super::personality::{Personality, cunning};
use super::{Brains, Facts};

/// What a mob's brain was told and said at its last think. Never saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Thought {
    pub inputs: Inputs,
    /// Its net's score for each intention: `None` when its category has no
    /// trained net and the hand-written scores chose.
    pub outputs: Option<[i32; OUTPUTS]>,
}

/// What `mob`, thinking as `category`, is told of itself and those `around`
/// it, and its brain's scores, if `brains` has a net for it.
pub(crate) fn judge(
    mob: &Mob,
    (around, hives): (&Around, &Hives),
    (brains, category): (&Brains, Category),
    tick: u64,
) -> (Thought, Option<Judged>) {
    let reading = Reading {
        def: around.behaviours.of(mob.kind),
        facts: Facts::of(mob, around),
        hive: hives.of(mob),
        caster: MobMagic::of_member(mob.member(), mob.id, around.grimoire).is_some(),
        tick,
    };
    let inputs = Inputs::of(mob, &reading);
    let judged = brains.of(category).map(|net| Judged {
        scores: net.run(&inputs),
        roll: (mob.id, mob.think.thoughts()),
        cunning: cunning(mob.id),
    });
    let thought = Thought {
        inputs,
        outputs: judged.map(|judged| judged.scores),
    };
    (thought, judged)
}

/// For Inspect: whether a trained brain or the hand-written scores chose
/// for `mob`, and the brain's favourite intention when it has one.
pub(crate) fn describe(mob: &Mob) -> String {
    let outputs = mob.think.thought.and_then(|thought| thought.outputs);
    let traits: Vec<String> = (Personality::of(mob.id).named().iter())
        .map(|(name, value)| format!("{name} {value}"))
        .collect();
    let nature = format!("{}, cunning {}", traits.join(", "), cunning(mob.id));
    let Some(scores) = outputs else {
        return format!("Brain: hand-written scores (no trained net); {nature}");
    };
    let best = (super::SLOTS.iter().zip(scores)).max_by_key(|&(_, score)| score);
    let (intention, score) = best.expect("a brain has outputs");
    format!(
        "Brain: trained, likes {} best ({score}); {nature}",
        intention.name()
    )
}
