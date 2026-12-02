//! Running an order (woodwork plan PR 3): how long a run takes, the practice
//! it gives, and the sub-skills learned on first carrying a tool, as
//! Cooking's and Alchemy's.

use super::{Tool, WoodworkOrder};
use crate::craft::sub_root;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::item::Inventory;
use crate::skill::{SkillId, Skills};

/// Practice to a step's sub-skill each run, whatever comes of it (flowing up
/// to Woodwork; as Cooking's).
pub const WOOD_PRACTICE: u32 = 8;

/// Seconds a finish of oil or a potion takes.
pub const FINISH_SECONDS: u32 = 10;

impl Tool {
    /// Seconds a step with it takes untrained (Claude's first guesses:
    /// sawing, carving and turning slowest).
    pub fn first_seconds(self) -> u32 {
        match self {
            Self::Saw | Self::Chisel | Self::Lathe => 30,
            Self::Axe | Self::Froe | Self::Drawknife | Self::Mallet => 20,
        }
    }

    /// Seconds a step with it takes for these skills: less twice the ∛ of
    /// its sub-skill% (0 to 4), so a master takes 8 s less.
    pub fn seconds(self, skills: &Skills) -> u32 {
        self.first_seconds() - 2 * sub_root(skills, self.sub_skill()).min(4)
    }
}

/// Seconds one run of `order` takes: every step's time, and the finish's.
pub fn run_seconds(order: &WoodworkOrder, skills: &Skills) -> u32 {
    let finish = match &order.work {
        super::Work::Make {
            finish: Some(_), ..
        } => FINISH_SECONDS,
        _ => 0,
    };
    let steps: u32 = order.steps.iter().map(|tool| tool.seconds(skills)).sum();
    (steps + finish).max(1)
}

/// The same in action ticks.
pub fn run_ticks(order: &WoodworkOrder, skills: &Skills) -> u64 {
    u64::from(run_seconds(order, skills)) * ACTION_TICKS_PER_SECOND as u64
}

/// Learns the sub-skill of every woodworking tool carried and not yet
/// known, as Alchemy's apparatus (the Lathe's on first using it at a
/// Workbench, by practice): whether any was new.
pub fn learn_sub_skills(carried: &Inventory, skills: &mut Skills) -> bool {
    let mut learned = false;
    for tool in Tool::ALL {
        let shop = super::Workshop::default();
        let has = tool != Tool::Lathe && carried.woodwork_tool(tool, &shop).is_some();
        let Some(id) = SkillId::find(tool.sub_skill()) else {
            continue;
        };
        if has && !skills.knows(id) {
            skills.practise(id, 1);
            learned = true;
        }
    }
    learned
}
