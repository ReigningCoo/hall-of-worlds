//! What dying ends (`Effect::ends_at_death`): everything bad laid on a
//! creature, so it stands up again whole. What it ate, drank or was blessed
//! with goes on.

use super::effect::{Effect, Source};
use super::stat::Stat;
use crate::alcohol::Stage;
use crate::spell::{
    ANCHORED, CHILLED, CURSED, DARKENED, FRIGHTENED, PARALYSED, POISONED, Part, SLOWED, WEAKENED,
    WET,
};
use crate::vitals::Vital;

/// What spells leave that is bad for whoever it lies on.
const BAD_PARTS: [Part; 10] = [
    WET, CHILLED, PARALYSED, POISONED, CURSED, SLOWED, WEAKENED, DARKENED, FRIGHTENED, ANCHORED,
];

impl Effect {
    /// Whether dying ends it (and calls it off if it hasn't started):
    /// anything harmful by where it came from, or draining Health.
    pub fn ends_at_death(&self) -> bool {
        self.source.ends_at_death()
            || (self.bonuses.iter()).any(|bonus| {
                matches!(
                    bonus.stat,
                    Stat::Drain(Vital::Health) | Stat::DeadlyDrain(Vital::Health)
                )
            })
    }
}

impl Source {
    /// Whether dying ends any effect from this. Every source is named, so a
    /// new one has to be decided.
    fn ends_at_death(self) -> bool {
        match self {
            Source::Poison
            | Source::FungusPoison(_)
            | Source::Coated(_)
            | Source::Entangled(_)
            | Source::ShieldPierced
            | Source::Defending
            | Source::DefendRecharge
            | Source::Bleeding
            | Source::Gazed => true,
            // On their feet again, though still as drunk (`Alcohol::revived`).
            Source::Alcohol(stage) => stage == Stage::Collapsed,
            Source::Spell(part) => BAD_PARTS.contains(&part),
            Source::Eaten(_)
            | Source::Dev
            | Source::RawHerb
            | Source::EatenFruit(_)
            | Source::FruitEffects(_)
            | Source::EatenVegetable(_)
            | Source::VegetableEffects(_)
            | Source::Ointment
            | Source::Potion(_)
            | Source::Juice(_)
            | Source::Cordial(_)
            | Source::Drink
            | Source::EatenFungus(_)
            | Source::FungusEffects(_)
            | Source::FungusWindow(_)
            | Source::WellFed => false,
        }
    }
}

#[cfg(test)]
#[path = "death_tests.rs"]
mod tests;
