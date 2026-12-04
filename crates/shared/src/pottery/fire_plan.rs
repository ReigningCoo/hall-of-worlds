//! A firing's chance and least quality, on the crafting rules' sums
//! (`craft`): the chance by this firing's steps; quality from the
//! Greenware's materials (the clay moved by its forming), moved by the glaze
//! (or a vessel left unglazed, porous), then every step since the clay was
//! wedged, always at a kiln (a bench).

use super::{Firing, POTTERY};
use crate::craft::{Planned, WorkHistory, chance, least_quality, moved, sub_root};
use crate::herb::{skill_percent, skill_value};
use crate::item::Quality;
use crate::skill::Skills;

/// Quality steps for a vessel left unglazed: it seeps.
pub const UNGLAZED_STEPS: i32 = -1;

/// Whole quality steps from the glaze, or its lack.
pub fn fire_steps(firing: &Firing) -> i32 {
    match (firing.glazing(), firing.check()) {
        (Some(glazing), _) => glazing.steps(),
        (None, Ok(product)) if product.holds_liquid() => UNGLAZED_STEPS,
        (None, _) => 0,
    }
}

/// The history a pot has once fired: its forming's, then each firing step's
/// sub-skill and tool (the Kiln's through `WorkHistory::add_bench_step`).
pub fn fire_history(firing: &Firing, skills: &Skills) -> WorkHistory {
    let mut history = firing
        .work()
        .map(|work| work.history.clone())
        .unwrap_or_default();
    for step in firing.steps {
        let root = sub_root(skills, step.tool.sub_skill());
        match (step.tool.item(), step.tool.bench()) {
            (Some(kind), _) => history.add_step(kind, root, step.quality),
            (None, Some(bench)) => history.add_bench_step(bench, root),
            (None, None) => {}
        }
    }
    history
}

/// What a checked firing comes to for a crafter with `skills`, before the
/// server's rolls.
pub fn plan_firing(firing: &Firing, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, POTTERY));
    let chance = chance(skill, firing.steps.len() as u32, 0);
    let history = fire_history(firing, skills);
    let start = firing.work().map_or(Quality::Common, |work| work.materials);
    let materials = moved(start, fire_steps(firing));
    let quality = least_quality(materials, chance, &history, true);
    Planned {
        chance,
        history,
        quality,
    }
}
