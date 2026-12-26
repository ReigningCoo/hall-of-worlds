//! Mobs' looks, rolled from their own hashes: each trait's choices equally likely,
//! unless the kind has weights for it (`WEIGHTS`), as highland cattle's coats; only
//! among those its gender may have.

use super::TRIES;
use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::sheet::{Appearance, DragonForm, Trait};

/// How likely each choice is, in order, for a kind's trait: highland cattle are
/// mostly red-brown (owner, from the breed's records): 60 red-brown, 22
/// yellow-brown, 6 silvery brown, 6 black, and 6 brindled, split between the two
/// brindles. Kept cattle never have an aurochs's coat or eel stripe (the last
/// choices), which are for wild cattle. Donkeys are mostly grey-dun with a
/// dark cross, mules mostly pale-pointed and reindeer mostly pale-necked. Cocks
/// mostly have hackles, drakes a green head and quail their sex's breast; ducks
/// are mostly white or mallard, turkeys white or bronze, guineafowl pearl grey and
/// pigeons blue-grey with a shining neck. One mute swan in 200 is black.
const WEIGHTS: &[(CreatureKind, Trait, &[u64])] = &[
    (CreatureKind::Coo, Trait::CoatColour, &[60, 22, 6, 6, 3, 3]),
    (
        CreatureKind::Cattle,
        Trait::CoatColour,
        &[1, 1, 1, 1, 1, 0, 0],
    ),
    (
        CreatureKind::Cattle,
        Trait::Markings,
        &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0],
    ),
    (CreatureKind::Donkey, Trait::CoatColour, &[6, 2, 1, 1, 2]),
    (CreatureKind::Donkey, Trait::Markings, &[1, 5, 3]),
    (CreatureKind::Mule, Trait::CoatColour, &[3, 3, 2, 1, 2, 1]),
    (CreatureKind::Mule, Trait::Markings, &[3, 4, 1, 1]),
    (CreatureKind::Reindeer, Trait::Markings, &[1, 4]),
    (CreatureKind::Chicken, Trait::Markings, &[1, 3, 1]),
    (CreatureKind::Duck, Trait::FeatherColour, &[3, 4, 4, 1, 1]),
    (CreatureKind::Duck, Trait::Markings, &[1, 4]),
    (
        CreatureKind::MuscovyDuck,
        Trait::FeatherColour,
        &[3, 3, 1, 1],
    ),
    (CreatureKind::Turkey, Trait::FeatherColour, &[3, 1, 4, 1, 1]),
    (CreatureKind::Turkey, Trait::Markings, &[2, 1]),
    (CreatureKind::Guineafowl, Trait::FeatherColour, &[6, 1, 1]),
    (CreatureKind::Guineafowl, Trait::Markings, &[4, 1]),
    (CreatureKind::Pigeon, Trait::FeatherColour, &[5, 2, 1, 1, 1]),
    (CreatureKind::Pigeon, Trait::Markings, &[1, 4, 1]),
    (CreatureKind::MuteSwan, Trait::FeatherColour, &[199, 1]),
    (CreatureKind::Quail, Trait::FeatherColour, &[6, 1, 1, 1]),
    (CreatureKind::Quail, Trait::Markings, &[1, 4, 4]),
];

/// The weights for a kind's trait, if it has any; otherwise all choices are even.
pub(super) fn weights(kind: CreatureKind, which: Trait) -> Option<&'static [u64]> {
    WEIGHTS
        .iter()
        .find(|(of, trait_, _)| *of == kind && *trait_ == which)
        .map(|(_, _, weights)| *weights)
}

/// The choice a roll lands on among these weights.
pub(super) fn weighted(rolled: u64, weights: &[u64]) -> u8 {
    let mut left = rolled % weights.iter().sum::<u64>().max(1);
    let place = weights.iter().position(|&weight| {
        let here = left < weight;
        left -= weight.min(left);
        here
    });
    place.unwrap_or(0) as u8
}

/// A look for a creature of this kind and gender, by the rolls given (then
/// `Appearance::fitted`, for its beard).
pub(super) fn looks(roll: &impl Fn(i64) -> u64, kind: CreatureKind, gender: Gender) -> Appearance {
    let chosen = |(place, &which): (usize, &Trait)| {
        let rolled = roll(TRIES * 2 + 1 + place as i64);
        let choices = which.choices_for(kind);
        // Each choice's weight, none for one only another gender has.
        let weights: Vec<u64> = match weights(kind, which) {
            Some(weights) => weights.to_vec(),
            None => vec![1; choices.len()],
        };
        let suited: Vec<u64> = weights
            .iter()
            .zip(choices)
            .map(|(&weight, choice)| if choice.suits(gender) { weight } else { 0 })
            .collect();
        (which, weighted(rolled, &suited))
    };
    Appearance(kind.def().looks.iter().enumerate().map(chosen).collect())
}

impl super::Spawn {
    /// The same as one living on the planet whose dragons have this form
    /// (`DragonForm::of_planet`); a developer's mob keeps the form it was rolled.
    pub fn on_planet(mut self, dragons: DragonForm) -> Self {
        self.appearance = self.appearance.in_form(self.kind, dragons);
        self
    }
}

#[cfg(test)]
mod tests;
