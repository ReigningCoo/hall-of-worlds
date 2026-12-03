//! Practice and learning (smithing plan PR 3): each run practises the
//! general sub-skills its steps draw on, and the product one its draft is
//! checked against; the general ones are learned on first carrying a tool a
//! step uses, as Alchemy's apparatus and Woodwork's tools.

use super::{Smithy, Step};
use crate::item::Inventory;
use crate::skill::{SkillId, Skills};

/// Practice to each sub-skill a run uses, whatever comes of it (flowing up
/// to Smithing; as Woodwork's).
pub const SMITH_PRACTICE: u32 = 8;

/// Learns the general sub-skills of every step whose tools are all carried
/// and not yet known: whether any was new.
pub fn learn_sub_skills(carried: &Inventory, skills: &mut Skills) -> bool {
    let mut learned = false;
    let smithy = Smithy::default();
    for step in Step::ALL {
        if carried.smith_step(step, &smithy).is_none() {
            continue;
        }
        for path in step.skills() {
            let Some(id) = SkillId::find(path) else {
                continue;
            };
            if !skills.knows(id) {
                skills.practise(id, 1);
                learned = true;
            }
        }
    }
    learned
}
