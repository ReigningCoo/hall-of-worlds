//! A spell's lasting effect cast again on someone it already lies on (owner,
//! 2026-12-09): the new time is added to what is left of the old, and each
//! bonus keeps the stronger of the two, so recasting never weakens it.

use super::effect::{Effect, Source};
use super::stat::{Amount, Bonus};

impl Effect {
    /// This new effect laid over `old`, from the same spell's part: ending
    /// as much later as `old` had left at this one's start, with the
    /// stronger of each bonus. Anything not a spell's comes back unchanged.
    pub fn stacked_on(mut self, old: &Effect) -> Effect {
        if !matches!(self.source, Source::Spell(_)) || old.source != self.source {
            return self;
        }
        if let (Some(end), Some(old_end)) = (self.end, old.end) {
            self.end = Some(end + old_end.saturating_sub(self.start));
        }
        for bonus in &mut self.bonuses {
            let alike = old.bonuses.iter().find(|o| same_kind(o, bonus));
            if let Some(&old) = alike
                && size(old) > size(*bonus)
            {
                *bonus = old;
            }
        }
        self
    }
}

/// Whether two bonuses change the same stat the same way (flat or percent).
fn same_kind(a: &Bonus, b: &Bonus) -> bool {
    a.stat == b.stat
        && matches!(
            (a.amount, b.amount),
            (Amount::Flat(_), Amount::Flat(_)) | (Amount::Percent(_), Amount::Percent(_))
        )
}

/// How strong a bonus is, either way: a Slow's −30% is stronger than −15%.
fn size(bonus: Bonus) -> u32 {
    match bonus.amount {
        Amount::Flat(milli) | Amount::Percent(milli) => milli.unsigned_abs(),
    }
}
