//! Learning Jewellery's sub-skills (jewellery plan): each tool's on first
//! carrying it, as Alchemy's apparatus and the other crafts' tools. The
//! Lap's Gem Cutting, a Lapidary Wheel's own, is learned on first using one
//! (the server, jewellery plan PR 3).

use super::Tool;
use crate::item::Inventory;
use crate::skill::{SkillId, Skills};

/// Learns the sub-skill of every jewellery tool carried and not yet known:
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
