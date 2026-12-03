//! A making's chance and least quality, on the crafting rules' sums
//! (`craft`): the chance by the row's steps (the finish one more), quality
//! from the parts' least, moved by the wood (riven for what wants it, green
//! for what doesn't, points hardened at a fire), every step's sub-skill and
//! tool, 10% more at a Workbench, and Rare at most away from one (owner).

use super::{Making, Product, Tool, WOODWORK, tool_kind};
use crate::craft::{Planned, WorkHistory, chance, least_material_quality, least_quality, moved};
use crate::craft::{outcome, sub_root};
use crate::crafting_bench::Craft;
use crate::herb::{skill_percent, skill_value};
use crate::item::Quality;
use crate::skill::Skills;

/// Quality steps for riven wood in what wants it (bows, shafts, casks).
pub const RIVEN_STEPS: i32 = 1;
/// Quality steps for green wood in what wants it seasoned.
pub const GREEN_STEPS: i32 = -1;
/// Quality steps for points hardened at a fire.
pub const HARDENED_STEPS: i32 = 1;

/// Quality steps for a lock, hinges or corner plates fitted (PR 10).
pub const FITTED_STEPS: i32 = 1;

/// The best quality away from a Workbench (owner).
pub const AWAY_BEST: Quality = Quality::Rare;

/// Whole quality steps from the wood itself.
pub fn wood_steps(making: &Making, product: &Product) -> i32 {
    let mut steps = 0;
    if product.wants_riven() && making.riven() {
        steps += RIVEN_STEPS;
    }
    if product.wants_seasoned && making.green() {
        steps += GREEN_STEPS;
    }
    if product.hardens() && making.at_fire_with_mallet() {
        steps += HARDENED_STEPS;
    }
    if (making.metal.iter()).any(|item| super::Fit::of(item).is_some_and(super::Fit::betters)) {
        steps += FITTED_STEPS;
    }
    steps
}

/// The steps the chance counts: the row's, and the finish.
pub fn chance_steps(making: &Making) -> u32 {
    making.steps.len() as u32 + u32::from(making.finish.is_some())
}

/// `quality` held to Rare away from a Workbench.
pub fn capped(quality: Quality, workbench: bool) -> Quality {
    match workbench {
        true => quality,
        false => quality.min(AWAY_BEST),
    }
}

/// What a checked making comes to for a crafter with `skills`, before the
/// server's rolls.
pub fn plan_making(making: &Making, product: &Product, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, WOODWORK));
    let chance = chance(skill, chance_steps(making), 0);
    let mut history = WorkHistory::default();
    for step in making.steps {
        let root = sub_root(skills, step.tool.sub_skill());
        match (step.tool, tool_kind(step.tool)) {
            (Tool::Lathe, _) | (_, None) => history.add_bench_step(Craft::Workbench, root),
            (_, Some(kind)) => history.add_step(kind, root, step.quality),
        }
    }
    let parts = least_material_quality(making.parts.iter().chain(making.metal).copied());
    let materials = moved(parts, wood_steps(making, product));
    let quality = least_quality(materials, chance, &history, making.place.workbench);
    Planned {
        chance,
        history,
        quality: capped(quality, making.place.workbench),
    }
}

/// The server's rolls on a plan (`craft::outcome`), held to Rare away from a
/// Workbench: `None` when it fails.
pub fn rolled(
    planned: &Planned,
    workbench: bool,
    chance_roll: u32,
    luck_roll: u32,
) -> Option<Quality> {
    outcome(planned, chance_roll, luck_roll).map(|quality| capped(quality, workbench))
}
