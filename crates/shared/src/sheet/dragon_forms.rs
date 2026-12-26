//! A dragon's form (dragons plan, owner): one kind, long and wingless or heavier with a
//! pair of wings or two, all on four legs. Each planet has dragons of one form only,
//! worked out from its seed (`DragonForm::of_planet`); what one is told of is only that
//! dragon's own look (`Trait::Form`).

use super::looks::{Choice, word};
use super::{Appearance, Trait};
use crate::creature::CreatureKind;
use crate::world::PoisSeed;

/// The form of a dragon's body. Saved by place in `ALL`, so new ones go at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DragonForm {
    /// Western: heavy, with a pair of wings.
    Winged,
    /// Western, with two.
    FourWinged,
    /// Eastern: long, thin and winding, with none.
    Wingless,
}

const FORMS: &[Choice] = &[
    word("A pair of wings"),
    word("Two pairs of wings"),
    word("Long and wingless"),
];

/// The forms a kind has, as choices of its look.
pub(super) fn dragon_forms(kind: CreatureKind) -> &'static [Choice] {
    match kind.def().looks.contains(&Trait::Form) {
        true => FORMS,
        false => &[],
    }
}

impl DragonForm {
    /// Every form, by its place among the look's choices.
    pub const ALL: [Self; 3] = [Self::Winged, Self::FourWinged, Self::Wingless];

    /// How likely a planet is to have each, in the same order: even, a first guess (the
    /// owner hasn't said).
    const WEIGHTS: [u64; 3] = [1, 1, 1];

    /// The one form every dragon has on the planet whose secret pois seed
    /// (`WorldSeed::pois`) is `pois`.
    pub fn of_planet(pois: impl Into<PoisSeed>) -> Self {
        let mut rng = pois.into().derive("dragons").rng();
        let forms: Vec<_> = Self::ALL.into_iter().zip(Self::WEIGHTS).collect();
        rng.pick_weighted(&forms)
    }
}

impl Appearance {
    /// A dragon's form, the first if not given; `None` for any kind without one.
    pub fn dragon_form(&self, kind: CreatureKind) -> Option<DragonForm> {
        if !kind.def().looks.contains(&Trait::Form) {
            return None;
        }
        let chosen = self.0.get(&Trait::Form).copied().unwrap_or(0);
        DragonForm::ALL.get(usize::from(chosen)).copied()
    }

    /// The same look in this form, for a kind that has one: any other's as it was.
    pub fn in_form(mut self, kind: CreatureKind, form: DragonForm) -> Self {
        if kind.def().looks.contains(&Trait::Form) {
            let place = DragonForm::ALL.iter().position(|one| *one == form);
            self.0.insert(Trait::Form, place.unwrap_or(0) as u8);
        }
        self
    }
}

#[cfg(test)]
mod tests;
