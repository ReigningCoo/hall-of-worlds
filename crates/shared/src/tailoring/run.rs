//! How long tailoring takes and what it teaches (tailoring plan PR 3): each
//! tool's time (owner: about 10 s the Cards and Shears, 30 s the Spindle and
//! Vat, 40 s the Needle, 60 s the Band Loom), a tenth less for each point
//! of its sub-skill's ∛ (at most half), practice a step, and sub-skills
//! learned on first carrying a tool, as the other crafts'.

use super::{TailorStep, Tool};
use crate::craft::sub_root;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::item::Inventory;
use crate::skill::{SkillId, Skills};

/// Practice to a step's sub-skill each run, whatever comes of it (flowing
/// up to Tailoring; as the other crafts').
pub const TAILOR_PRACTICE: u32 = 8;

impl Tool {
    /// Seconds a step with it takes untrained.
    pub fn first_seconds(self) -> u32 {
        match self {
            Self::Cards | Self::Shears => 10,
            Self::Spindle | Self::Vat => 30,
            Self::Needle => 40,
            Self::BandLoom => 60,
        }
    }

    /// Seconds a step with it takes for these skills: a tenth less for each
    /// point of the ∛ of its sub-skill% (0 to 4.6), at most half.
    pub fn seconds(self, skills: &Skills) -> u32 {
        let root = sub_root(skills, self.sub_skill()).min(5);
        self.first_seconds() * (10 - root) / 10
    }
}

/// Seconds one run of `steps` takes.
pub fn run_seconds(steps: &[TailorStep], skills: &Skills) -> u32 {
    (steps
        .iter()
        .map(|step| step.tool.seconds(skills))
        .sum::<u32>())
    .max(1)
}

/// The same in action ticks.
pub fn run_ticks(steps: &[TailorStep], skills: &Skills) -> u64 {
    u64::from(run_seconds(steps, skills)) * ACTION_TICKS_PER_SECOND as u64
}

/// Learns the sub-skill of every tailoring tool carried and not yet known:
/// whether any was new.
pub fn learn_sub_skills(carried: &Inventory, skills: &mut Skills) -> bool {
    let mut learned = false;
    for tool in Tool::ALL {
        let Some(id) = SkillId::find(tool.sub_skill()) else {
            continue;
        };
        let has = (carried.stacks_where(|top| Tool::of_item(top) == Some(tool)))
            .next()
            .is_some();
        if has && !skills.knows(id) {
            skills.practise(id, 1);
            learned = true;
        }
    }
    learned
}
