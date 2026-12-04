//! How long pottery takes and the practice it gives (glass and pottery plan
//! PR 3). Drying is part of the first firing, never a clock on a waiting
//! item (owner).

use super::Tool;
use crate::craft::sub_root;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::skill::Skills;

/// Practice to a step's sub-skill each run, whatever comes of it (flowing up
/// to Pottery; as Glassblowing's).
pub const POTTERY_PRACTICE: u32 = 8;

/// Seconds the first firing spends drying the pot before the bisque.
pub const DRYING_SECONDS: u32 = 60;

impl Tool {
    /// Seconds a step with it takes untrained (Claude's first guesses): a
    /// firing long, the handwork quick.
    pub fn first_seconds(self) -> u32 {
        match self {
            Self::Kiln => 90,
            Self::Wheel => 30,
            Self::WedgingWire | Self::TurningTool | Self::GlazeMop => 20,
        }
    }

    /// Seconds a step with it takes for these skills: less twice the ∛ of
    /// its sub-skill% (0 to 4), so a master takes 8 s less.
    pub fn seconds(self, skills: &Skills) -> u32 {
        self.first_seconds() - 2 * sub_root(skills, self.sub_skill()).min(4)
    }
}

/// Seconds a forming with these steps takes: every step's time.
pub fn form_seconds(steps: &[Tool], skills: &Skills) -> u32 {
    steps
        .iter()
        .map(|tool| tool.seconds(skills))
        .sum::<u32>()
        .max(1)
}

/// Seconds a firing with these steps takes: every step's time, the first
/// firing's drying too.
pub fn fire_seconds(steps: &[Tool], skills: &Skills) -> u32 {
    form_seconds(steps, skills) + DRYING_SECONDS
}

/// Seconds in action ticks.
pub fn ticks(seconds: u32) -> u64 {
    u64::from(seconds) * ACTION_TICKS_PER_SECOND as u64
}
