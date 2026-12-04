//! Learning Pottery's sub-skills (glass and pottery plan): each carried
//! tool's on first carrying it, as the other crafts' tools. Throwing and
//! Firing, the Potter's Wheel's and the Kiln's own, are learned on first
//! using one (by their practice, the server's, glass and pottery plan PR 4).

use super::Tool;
use crate::item::Inventory;
use crate::skill::{SkillId, Skills};

/// Learns the sub-skill of every pottery tool carried and not yet known:
/// whether any was new.
pub fn learn_sub_skills(carried: &Inventory, skills: &mut Skills) -> bool {
    let mut learned = false;
    for tool in Tool::ALL {
        let Some(kind) = tool.item() else {
            continue;
        };
        let Some(id) = SkillId::find(tool.sub_skill()) else {
            continue;
        };
        if carried.count_of(kind) > 0 && !skills.knows(id) {
            skills.practise(id, 1);
            learned = true;
        }
    }
    learned
}
