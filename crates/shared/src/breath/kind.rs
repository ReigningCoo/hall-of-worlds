//! The four breaths, and which of the spells' effects each one is.

use serde::{Deserialize, Serialize};

use crate::skill::Skills;
use crate::spell::{Effect, EffectStep};

/// What a creature breathes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BreathKind {
    /// Burns, dries the wet, lights fireplaces and sets off flaming traps.
    Fire,
    /// Harms, may chill, and freezes water to walk on.
    Cold,
    /// Scalds, puts fires out and leaves a cloud that hides what is in it.
    Steam,
    /// Poisons: no harm at once, all of it over the poison's time.
    Poison,
}

impl BreathKind {
    pub const ALL: [Self; 4] = [Self::Fire, Self::Cold, Self::Steam, Self::Poison];

    /// Its name in the game's text.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Fire => "Fire",
            Self::Cold => "Cold",
            Self::Steam => "Steam",
            Self::Poison => "Poison",
        }
    }

    /// The spells' effects it is, landing as a spell's effect step does.
    pub fn effects(self) -> EffectStep {
        let effects = match self {
            Self::Fire => vec![(Effect::Fire, 1)],
            // Void reverses what follows: cold and ice.
            Self::Cold => vec![(Effect::Void, 1), (Effect::Fire, 1), (Effect::Water, 1)],
            Self::Steam => vec![(Effect::Fire, 1), (Effect::Water, 1)],
            Self::Poison => vec![(Effect::Poison, 1)],
        };
        EffectStep { effects }
    }

    /// Skills as a creature breathing this at `percent` has them: its effects'
    /// and no others.
    pub fn skills(self, percent: u32) -> Skills {
        let mut skills = Skills::default();
        for (effect, _) in self.effects().effects {
            skills.set_percent(effect.skill(), percent);
        }
        skills
    }

    /// The share of the spells' harm it does, in percent, so all four take
    /// about as much: steam's own harm is half again fire's, and cold may
    /// chill as well.
    pub const fn harm_percent(self) -> u32 {
        match self {
            Self::Fire | Self::Poison => 25,
            Self::Cold => 22,
            Self::Steam => 17,
        }
    }
}
