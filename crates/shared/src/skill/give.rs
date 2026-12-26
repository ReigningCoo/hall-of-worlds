//! Knowledge given, not practised: one node gains whole points of its
//! percentage, up to a limit, and nothing flows up to those above it (runes:
//! owner).

use super::practice::VALUE_SCALE;
use super::{SkillId, Skills};

impl Skills {
    /// Raises this node alone by `points` percentage points, to no more than
    /// `most` percent. One already there keeps what it has. Whether it rose.
    pub fn give(&mut self, id: SkillId, points: u32, most: u32) -> bool {
        let (value, most) = (self.value(id), most * VALUE_SCALE);
        if value >= most {
            return false;
        }
        let value = u64::from((value + points * VALUE_SCALE).min(most));
        let scale = u64::from(VALUE_SCALE);
        // Rounded up, or its value would come out just short.
        let practice = (value * value * value).div_ceil(scale * scale * scale);
        let learned = self.0.entry(id).or_default();
        learned.practice = learned.practice.max(practice as u32);
        learned.best = learned.best.max(learned.practice);
        true
    }
}

#[cfg(test)]
mod tests;
