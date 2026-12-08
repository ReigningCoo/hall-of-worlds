//! A spell's beats for casting gestures (animation plan PR 5): every where
//! (merged ones too) and every effect step in the order the server resolves
//! them, so a client can act a cast out step by step, its own or anyone's it
//! sees (`protocol::CastNews`).

use serde::{Deserialize, Serialize};

use super::design::{Spell, Step};
use super::effect::Effect;
use super::place::Where;

/// One step of a cast as seen: a where sending what it carries, or an effect
/// step by its first effect (Void too).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Beat {
    Send(Where),
    Flourish(Option<Effect>),
}

/// `spell`'s beats: each where step's wheres in turn, then each effect step.
pub fn beats(spell: &Spell) -> Vec<Beat> {
    let mut beats = Vec::new();
    for step in &spell.steps {
        match step {
            Step::Where(step) => beats.extend(step.parts().map(|part| Beat::Send(part.place))),
            Step::Effects(step) => {
                let first = step.effects.first().map(|&(effect, _)| effect);
                beats.push(Beat::Flourish(first));
            }
        }
    }
    beats
}

/// The beat of `spell`'s step at `step`, its where at `part` (0 for an
/// effect step): its place in `beats`.
pub fn beat_of(spell: &Spell, step: usize, part: usize) -> usize {
    let before: usize = (spell.steps.iter().take(step))
        .map(|step| match step {
            Step::Where(step) => step.len(),
            Step::Effects(_) => 1,
        })
        .sum();
    before + part
}

#[cfg(test)]
mod tests;
