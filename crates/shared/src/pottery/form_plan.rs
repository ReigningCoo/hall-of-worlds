//! A forming's chance and least quality, on the crafting rules' sums
//! (`craft`): the chance by its steps, halved again when not wedged; quality
//! from the clay, moved by its body and temper (`form_steps`), then every
//! step's sub-skill and tool, always at a wheel (a bench).

use super::{Forming, POTTERY, Temper};
use crate::craft::{Planned, WorkHistory, chance, least_quality, moved, outcome, sub_root};
use crate::herb::{skill_percent, skill_value};
use crate::item::Quality;
use crate::material::Material;
use crate::skill::Skills;

/// The chance's extra halvings when the clay isn't wedged: air pockets.
pub const UNWEDGED_HALVINGS: u32 = 1;
/// Quality steps when the clay isn't wedged.
pub const UNWEDGED_STEPS: i32 = -1;
/// Quality steps for earthenware or stoneware thrown untempered: it cracks
/// drying.
pub const UNTEMPERED_STEPS: i32 = -1;
/// Quality steps for porcelain: fine and white.
pub const PORCELAIN_STEPS: i32 = 1;
/// Quality steps for porcelain tempered: no longer fine.
pub const TEMPERED_PORCELAIN_STEPS: i32 = -1;

/// Whole quality steps from the clay and how it was worked.
pub fn form_steps(forming: &Forming) -> i32 {
    let porcelain = forming.body() == Some(Material::Porcelain);
    let mut steps = 0;
    match (porcelain, forming.temper()) {
        (true, None) => steps += PORCELAIN_STEPS,
        (true, Some(_)) => steps += PORCELAIN_STEPS + TEMPERED_PORCELAIN_STEPS,
        (false, None) => steps += UNTEMPERED_STEPS,
        (false, Some(Temper::Sand | Temper::Grog)) => {}
    }
    if !forming.wedged() {
        steps += UNWEDGED_STEPS;
    }
    steps
}

/// The history a forming's steps leave: each tool's sub-skill and quality,
/// the wheel's through `WorkHistory::add_bench_step` (it is no item).
pub fn form_history(forming: &Forming, skills: &Skills) -> WorkHistory {
    let mut history = WorkHistory::default();
    for step in forming.steps {
        let root = sub_root(skills, step.tool.sub_skill());
        match (step.tool.item(), step.tool.bench()) {
            (Some(kind), _) => history.add_step(kind, root, step.quality),
            (None, Some(bench)) => history.add_bench_step(bench, root),
            (None, None) => {}
        }
    }
    history
}

/// The clay's quality moved by `form_steps`: what the Greenware keeps as its
/// materials' (`craft::WorkForm::materials`), for the firing to start from.
pub fn form_materials(forming: &Forming) -> Quality {
    let clay = forming.clay.quality.unwrap_or(Quality::Common);
    moved(clay, form_steps(forming))
}

/// What a checked forming comes to for a crafter with `skills`, before the
/// server's rolls: the Greenware's quality.
pub fn plan_forming(forming: &Forming, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, POTTERY));
    let extra = match forming.wedged() {
        true => 0,
        false => UNWEDGED_HALVINGS,
    };
    let chance = chance(skill, forming.steps.len() as u32, extra);
    let history = form_history(forming, skills);
    let quality = least_quality(form_materials(forming), chance, &history, true);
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
