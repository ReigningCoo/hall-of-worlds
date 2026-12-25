//! What decay does to food and materials (owner): eating gives its healing,
//! Well Fed and effects for as long × its condition; a material used in a
//! craft counts a quality step worse below 75%, two below 50% and three
//! below 25%.

use super::{Condition, FULL};
use crate::bonus::{Effect, Source};
use crate::item::{Item, Quality};

/// Quality steps lost as a material at `now` (hundredths of a percent).
pub fn material_steps(now: u16) -> u32 {
    [7_500, 5_000, 2_500]
        .iter()
        .filter(|&&below| now < below)
        .count() as u32
}

/// `quality` as a material at `condition`.
pub fn as_material(quality: Quality, condition: Condition) -> Quality {
    (0..material_steps(condition.now)).fold(quality, |quality, _| quality.worse())
}

impl Item {
    /// In the condition of `whole`, which it was cut from, and decaying on
    /// from there; not lying anywhere yet.
    pub(crate) fn keep_condition_of(&mut self, whole: &Item) {
        self.condition = whole.condition;
        self.decay = whole.decay.clone();
        self.decay.lying_since = None;
    }

    /// Its quality as a material in a craft, worse as it has decayed: its own
    /// (none stays none while it is fresh enough to lose nothing).
    pub fn material_quality(&self) -> Option<Quality> {
        match material_steps(self.condition.now) {
            0 => self.quality,
            _ => Some(as_material(
                self.quality.unwrap_or_default(),
                self.condition,
            )),
        }
    }
}

/// Eaten food's `effects` at `condition`: each lasting its time × the
/// condition, poisons (and the ink cap's window) as long as ever.
pub fn freshened(effects: Vec<Effect>, condition: Condition) -> Vec<Effect> {
    effects
        .into_iter()
        .map(|effect| freshen(effect, condition))
        .collect()
}

/// One eaten effect at `condition` (see `freshened`).
pub fn freshen(mut effect: Effect, condition: Condition) -> Effect {
    let kept = matches!(
        effect.source,
        Source::Poison | Source::FungusPoison(_) | Source::FungusWindow(_)
    );
    if let (false, Some(end)) = (kept, effect.end) {
        let span = end.saturating_sub(effect.start);
        effect.end = Some(effect.start + span * u64::from(condition.now) / u64::from(FULL));
    }
    effect
}
