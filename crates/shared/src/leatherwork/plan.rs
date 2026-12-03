//! A making's chance and least quality, on the crafting rules' sums
//! (`craft`): the chance by the row's steps (the finish one more) and the
//! Leatherwork skill, quality from the materials' least (leather, thread,
//! buckles and rivets), every step's sub-skill and tool, and 10% more at a
//! Leatherworker's Bench.

use super::{LEATHERWORK, Making};
use crate::craft::{Planned, WorkHistory, chance, least_material_quality, least_quality};
use crate::craft::{outcome, sub_root};
use crate::herb::{skill_percent, skill_value};
use crate::item::Quality;
use crate::skill::Skills;

/// The steps the chance counts: the row's, and the finish.
pub fn chance_steps(making: &Making) -> u32 {
    making.steps.len() as u32 + u32::from(making.finish.is_some())
}

/// What a checked making comes to for a crafter with `skills`, before the
/// server's rolls.
pub fn plan_making(making: &Making, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, LEATHERWORK));
    let chance = chance(skill, chance_steps(making), 0);
    let mut history = WorkHistory::default();
    for step in making.steps {
        let root = sub_root(skills, step.tool.sub_skill());
        history.add_step(step.tool.item(), root, step.quality);
    }
    let materials = (making.leather.iter())
        .chain(making.thread.as_ref())
        .chain(making.metal)
        .copied();
    let materials = least_material_quality(materials);
    let quality = least_quality(materials, chance, &history, making.bench);
    Planned {
        chance,
        history,
        quality,
    }
}

/// The server's rolls on a plan (`craft::outcome`): `None` when it fails.
pub fn rolled(planned: &Planned, chance_roll: u32, luck_roll: u32) -> Option<Quality> {
    outcome(planned, chance_roll, luck_roll)
}
