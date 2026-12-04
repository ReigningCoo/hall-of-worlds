//! Learning Glassblowing's sub-skills (glass and pottery plan): each tool's
//! on first carrying it, as the other crafts' tools. The lehr's Annealing,
//! a Glass Furnace's own, is learned on first using one (by its practice,
//! the server's, glass and pottery plan PR 4).

use super::Tool;
use crate::item::Inventory;
use crate::skill::{SkillId, Skills};

/// Learns the sub-skill of every glassblowing tool carried and not yet
/// known: whether any was new.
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
