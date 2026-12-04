//! A blowing's chance and least quality, on the crafting rules' sums
//! (`craft`): the chance by its steps, halved again without the lehr; quality
//! from the glass, moved by its colour (seedy green forest glass a step
//! down), the lehr left out and a mould, then every step's sub-skill and
//! tool, always at a furnace (a bench).

use super::{Blowing, GLASSBLOWING};
use crate::craft::{Planned, WorkHistory, chance, least_quality, moved, outcome, sub_root};
use crate::crafting_bench::Craft;
use crate::glass::GlassColour;
use crate::herb::{skill_percent, skill_value};
use crate::item::Quality;
use crate::skill::Skills;

/// The chance's extra halvings when the lehr is left out.
pub const UNANNEALED_HALVINGS: u32 = 1;
/// Quality steps when the lehr is left out: strained glass.
pub const UNANNEALED_STEPS: i32 = -1;
/// Quality steps for a mould: plainer than free-blown.
pub const MOULD_STEPS: i32 = -1;
/// Quality steps for green forest glass: bubbly and seedy.
pub const GREEN_STEPS: i32 = -1;

/// Whole quality steps from the glass and how it was worked.
pub fn glass_steps(blowing: &Blowing) -> i32 {
    let mut steps = 0;
    if blowing.colour() == Some(GlassColour::Green) {
        steps += GREEN_STEPS;
    }
    if !blowing.annealed() {
        steps += UNANNEALED_STEPS;
    }
    if blowing.mould {
        steps += MOULD_STEPS;
    }
    steps
}

/// The history a blowing's steps leave: each tool's sub-skill and quality,
/// the lehr's through `WorkHistory::add_bench_step` (it is no item).
pub fn blow_history(blowing: &Blowing, skills: &Skills) -> WorkHistory {
    let mut history = WorkHistory::default();
    for step in blowing.steps {
        let root = sub_root(skills, step.tool.sub_skill());
        match step.tool.item() {
            Some(kind) => history.add_step(kind, root, step.quality),
            None => history.add_bench_step(Craft::GlassFurnace, root),
        }
    }
    history
}

/// What a checked blowing comes to for a crafter with `skills`, before the
/// server's rolls.
pub fn plan_blowing(blowing: &Blowing, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, GLASSBLOWING));
    let extra = match blowing.annealed() {
        true => 0,
        false => UNANNEALED_HALVINGS,
    };
    let chance = chance(skill, blowing.steps.len() as u32, extra);
    let history = blow_history(blowing, skills);
    let glass = blowing.glass.quality.unwrap_or(Quality::Common);
    let materials = moved(glass, glass_steps(blowing));
    let quality = least_quality(materials, chance, &history, true);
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
