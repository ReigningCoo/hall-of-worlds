//! What The Way Inn's own food and drink have done to a sheet (owner,
//! 2026-12-24): remembered while its player is in the inn (`note_taken`), and
//! undone as they leave (`leave_inns_effects`), as the inn's things stay there
//! (`item::OfInn`). What their own food and drink did stays.

use serde::{Deserialize, Serialize};

use super::{Sheet, Situation};
use crate::alcohol::{Alcohol, Drinker};
use crate::bonus::{Effect, Source};
use crate::creature::CreatureKind;

/// What on a sheet is the inn's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FromInn {
    /// Whose effects, on it or still to start, are the inn's.
    laid: Vec<Source>,
    /// The alcohol there would be in it without the inn's drinks, once it
    /// has had one.
    sober: Option<Alcohol>,
}

/// A sheet's effects and alcohol just before something was eaten or drunk.
pub struct BeforeTaking {
    had: Vec<(Source, u64)>,
    alcohol: Alcohol,
}

impl Sheet {
    /// Each effect on it or still to start.
    fn all_effects(&self) -> impl Iterator<Item = &Effect> {
        let later = self.later.0.iter().map(|pending| &pending.effect);
        self.effects.0.iter().chain(later)
    }

    /// As it is before eating or drinking something, for `note_taken`.
    pub fn before_taking(&self) -> BeforeTaking {
        let had = self
            .all_effects()
            .map(|effect| (effect.source, effect.start));
        BeforeTaking {
            had: had.collect(),
            alcohol: self.alcohol,
        }
    }

    /// Something was eaten or drunk at `now`, the inn's (`inns`) or its own:
    /// what is newly on it since `before` is whichever's it was.
    pub fn note_taken(&mut self, before: &BeforeTaking, inns: bool, kind: CreatureKind, now: u64) {
        let new: Vec<Source> = (self.all_effects())
            .filter(|effect| !before.had.contains(&(effect.source, effect.start)))
            .map(|effect| effect.source)
            // The stage of drinking goes by the units below.
            .filter(|source| !matches!(source, Source::Alcohol(_)))
            .collect();
        self.from_inn.laid.retain(|source| !new.contains(source));
        if inns {
            self.from_inn.laid.extend(new);
        }
        if self.alcohol == before.alcohol {
            return;
        }
        let drinker = Drinker::of(self, kind);
        let units = self.alcohol.milli
            - before
                .alcohol
                .milli_at(now, drinker)
                .min(self.alcohol.milli);
        match (&mut self.from_inn.sober, inns) {
            (sober, true) => _ = sober.get_or_insert(before.alcohol),
            (Some(sober), false) => sober.drink(units, now, drinker),
            (None, false) => {}
        }
    }

    /// Leaving the inn: what its food and drink did ends. Whether there was
    /// any of it.
    pub fn leave_inns_effects(
        &mut self,
        kind: CreatureKind,
        situation: Situation,
        now: u64,
    ) -> bool {
        let from_inn = std::mem::take(&mut self.from_inn);
        if from_inn == FromInn::default() {
            return false;
        }
        let FromInn { laid, sober } = from_inn;
        self.change_effects(situation, now, |effects| {
            effects.0.retain(|effect| {
                let stage = matches!(effect.source, Source::Alcohol(_));
                !laid.contains(&effect.source) && !(stage && sober.is_some())
            });
        });
        self.later.forget(|effect| laid.contains(&effect.source));
        if let Some(sober) = sober {
            self.alcohol = sober;
            self.keep_alcohol(kind, situation, now);
        }
        true
    }

    /// It died: the alcohol in it no longer has it collapsed
    /// (`Alcohol::revived`).
    pub fn revive_alcohol(&mut self) {
        self.alcohol.revived();
        self.from_inn.sober.iter_mut().for_each(Alcohol::revived);
    }
}

#[cfg(test)]
mod tests;
