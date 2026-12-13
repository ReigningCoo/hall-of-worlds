//! The brains the arena trains, one per category of mob, and the set of
//! brains a bout's mobs think with: the one being tried for its category, the
//! hand-written scores for every other.

use crate::entities::arena_view::{Brains, Net};

/// A category of mob with a brain to train (hives have no creature yet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Brain {
    Prey,
    Predator,
    Warband,
    Caster,
}

impl Brain {
    pub(super) const ALL: [Self; 4] = [Self::Prey, Self::Predator, Self::Warband, Self::Caster];

    /// Its name, as the server's `think::Category` names it and its weights
    /// file is called.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Prey => "prey",
            Self::Predator => "predator",
            Self::Warband => "warband",
            Self::Caster => "caster",
        }
    }

    /// The category called `name`.
    pub(super) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|brain| brain.name() == name)
    }

    /// Brains with `net` for this category (none: hand-written scores) and
    /// the hand-written scores for the rest.
    pub(super) fn with(self, net: Option<Net>) -> Brains {
        let mut brains = Brains::default();
        let slot = match self {
            Self::Prey => &mut brains.prey,
            Self::Predator => &mut brains.predator,
            Self::Warband => &mut brains.warband,
            Self::Caster => &mut brains.caster,
        };
        *slot = net;
        brains
    }
}
