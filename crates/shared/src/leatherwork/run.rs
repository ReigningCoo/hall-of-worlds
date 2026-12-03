//! Running an order (leatherwork plan PR 5): how long a run takes, the
//! practice it gives, and the sub-skills learned on first carrying a tool,
//! as Woodwork's. Tanning's own sub-skill is learned by tanning.

use super::{LeatherJob, Leathershop, LeatherworkOrder, Tool};
use crate::craft::sub_root;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::item::Inventory;
use crate::skill::{SkillId, Skills};
use crate::tanning::TANNING;

/// Practice to a step's sub-skill each run, whatever comes of it (flowing
/// up to Leatherwork; as Woodwork's). Tanning's is `tanning::TAN_PRACTICE`.
pub const LEATHER_PRACTICE: u32 = 8;

/// Seconds a finish of oil or a potion takes; heating water at the Last
/// as long.
pub const FINISH_SECONDS: u32 = 10;

/// Seconds putting a hide into the Vat takes untrained: fleshing and
/// liming it first (Claude's first guess).
pub const TAN_SECONDS: u32 = 30;

impl Tool {
    /// Seconds a step with it takes untrained (Claude's first guesses:
    /// stitching slowest).
    pub fn first_seconds(self) -> u32 {
        match self {
            Self::Awl => 30,
            Self::RoundKnife | Self::Last | Self::Stamps => 20,
        }
    }

    /// Seconds a step with it takes for these skills: less twice the ∛ of
    /// its sub-skill% (0 to 4), so a master takes 8 s less.
    pub fn seconds(self, skills: &Skills) -> u32 {
        self.first_seconds() - 2 * sub_root(skills, self.sub_skill()).min(4)
    }
}

/// Seconds one run of `order` takes: tanning's, or every step's time and
/// the hot water's and finish's.
pub fn run_seconds(order: &LeatherworkOrder, skills: &Skills) -> u32 {
    let extra = match &order.job {
        LeatherJob::Tan { .. } => {
            return TAN_SECONDS - 2 * sub_root(skills, TANNING).min(4);
        }
        LeatherJob::Make { water, finish, .. } => {
            FINISH_SECONDS * (u32::from(water.is_some()) + u32::from(finish.is_some()))
        }
    };
    let steps: u32 = order.steps.iter().map(|tool| tool.seconds(skills)).sum();
    (steps + extra).max(1)
}

/// The same in action ticks.
pub fn run_ticks(order: &LeatherworkOrder, skills: &Skills) -> u64 {
    u64::from(run_seconds(order, skills)) * ACTION_TICKS_PER_SECOND as u64
}

/// Learns the sub-skill of every leatherworking tool carried and not yet
/// known, as Woodwork's tools: whether any was new.
pub fn learn_sub_skills(carried: &Inventory, skills: &mut Skills) -> bool {
    let mut learned = false;
    let shop = Leathershop::default();
    for tool in Tool::ALL {
        let Some(id) = SkillId::find(tool.sub_skill()) else {
            continue;
        };
        if carried.leather_tool(tool, &shop).is_some() && !skills.knows(id) {
            skills.practise(id, 1);
            learned = true;
        }
    }
    learned
}
