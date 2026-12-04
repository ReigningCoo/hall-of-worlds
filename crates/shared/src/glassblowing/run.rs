//! How long glasswork takes and the practice it gives (glass and pottery
//! plan PR 2). Melting and annealing are long steps inside the run, never a
//! clock on a waiting item (owner).

use super::Tool;
use crate::craft::sub_root;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::skill::Skills;

/// Practice to a step's sub-skill each run, whatever comes of it (flowing up
/// to Glassblowing; as Woodwork's).
pub const GLASS_PRACTICE: u32 = 8;

/// Seconds more a melt takes for each kilogram of glass it gives, past the
/// first.
pub const MELT_SECONDS_A_KG: u32 = 15;

impl Tool {
    /// Seconds a step with it takes untrained (Claude's first guesses):
    /// melting and annealing long, the hot work quick.
    pub fn first_seconds(self) -> u32 {
        match self {
            Self::GlassPot => 90,
            Self::Lehr => 60,
            Self::BlowingIron => 30,
            Self::Jacks | Self::Pontil => 20,
        }
    }

    /// Seconds a step with it takes for these skills: less twice the ∛ of
    /// its sub-skill% (0 to 4), so a master takes 8 s less.
    pub fn seconds(self, skills: &Skills) -> u32 {
        self.first_seconds() - 2 * sub_root(skills, self.sub_skill()).min(4)
    }
}

/// Seconds a melt giving `grams` of glass takes.
pub fn melt_seconds(grams: u32, skills: &Skills) -> u32 {
    let more = grams.saturating_sub(1).div_ceil(1000).saturating_sub(1);
    Tool::GlassPot.seconds(skills) + more * MELT_SECONDS_A_KG
}

/// Seconds a blowing with these steps takes: every step's time.
pub fn blow_seconds(steps: &[Tool], skills: &Skills) -> u32 {
    steps
        .iter()
        .map(|tool| tool.seconds(skills))
        .sum::<u32>()
        .max(1)
}

/// Seconds in action ticks.
pub fn ticks(seconds: u32) -> u64 {
    u64::from(seconds) * ACTION_TICKS_PER_SECOND as u64
}
