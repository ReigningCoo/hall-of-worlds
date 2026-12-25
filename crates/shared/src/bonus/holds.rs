//! Effects that hold their bearer still: collapsing drunk, a spell's Earth, a
//! floating eye's gaze, or being caught in a net, a trap or coils. A player
//! owes the time one lasts (`energy::TimeOwed::hold`), on the server and the
//! client alike.

use super::effect::{Effect, Source};
use super::effects::Effects;
use crate::alcohol::Stage;
use crate::spell::PARALYSED;

impl Effect {
    /// Whether it holds its bearer still.
    pub fn holds_still(&self) -> bool {
        match self.source {
            Source::Alcohol(Stage::Collapsed) | Source::Spell(PARALYSED) | Source::Gazed => true,
            Source::Entangled(tangle) => tangle.holds(),
            _ => false,
        }
    }

    /// How many ticks more it holds its bearer still at `now`: none if it
    /// doesn't.
    pub fn held_for(&self, now: u64) -> u64 {
        let end = self.end.filter(|_| self.holds_still());
        end.map_or(0, |end| end.saturating_sub(now.max(self.start)))
    }
}

/// How many ticks more a spell's paralysis among `effects` holds their bearer
/// still at `now`: the one hold that can be dispelled, giving back the time.
pub fn paralysed_for(effects: &[Effect], now: u64) -> u64 {
    let mut effects = effects.iter();
    let effect = effects.find(|effect| effect.source == Source::Spell(PARALYSED));
    effect.map_or(0, |effect| effect.held_for(now))
}

impl Effects {
    /// How many ticks more an effect from `source` holds their bearer still
    /// at `now`.
    pub fn held_by(&self, source: Source, now: u64) -> u64 {
        let effect = self.0.iter().find(|effect| effect.source == source);
        effect.map_or(0, |effect| effect.held_for(now))
    }
}

#[cfg(test)]
#[path = "holds_tests.rs"]
mod tests;
