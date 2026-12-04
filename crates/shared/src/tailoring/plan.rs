//! A process's or making's chance and least quality, on the crafting
//! rules' sums (`craft`): the chance by the row's steps and the Tailoring
//! skill, a step harder for each step the fibre takes hard (`Ease::Hard`)
//! while its sub-skill is low (fibre traits); quality from the materials'
//! least, every step's sub-skill and tool, 10% more at a bench, and a step
//! poorer for an unfixed dye (tailoring plan PR 2's rule).

use super::dye_bath::bath;
use super::making::cloth_of;
use super::stage::fibre_of;
use super::{Making, Process, Processed, TAILORING, TailorStep};
use crate::craft::sub_root;
use crate::craft::{Planned, StepUse, WorkHistory, least_material_quality, moved, outcome, plan};
use crate::fibre::{Ease, Fibre};
use crate::herb::{skill_percent, skill_value};
use crate::item::{Item, Quality};
use crate::skill::Skills;

/// A hard step counts once more while its sub-skill's root is below this.
pub const HARD_UNTIL_ROOT: u32 = 2;

/// The steps that are a step harder for this fibre and crafter.
pub fn hard_steps(steps: &[TailorStep], fibre: Option<Fibre>, skills: &Skills) -> u32 {
    let Some(fibre) = fibre else {
        return 0;
    };
    let hard = |step: &&TailorStep| {
        step.tool.ease(fibre) == Ease::Hard
            && sub_root(skills, step.tool.sub_skill()) < HARD_UNTIL_ROOT
    };
    steps.iter().filter(hard).count() as u32
}

fn planned<'a>(
    steps: &[TailorStep],
    materials: impl Iterator<Item = &'a Item>,
    fibre: Option<Fibre>,
    unfixed: bool,
    bench: bool,
    skills: &Skills,
) -> Planned {
    let skill = skill_percent(skill_value(skills, TAILORING));
    let uses: Vec<StepUse> = (steps.iter())
        .map(|step| StepUse {
            tool: step.tool.item(),
            root: sub_root(skills, step.tool.sub_skill()),
            quality: step.quality,
        })
        .collect();
    let materials = least_material_quality(materials);
    let extra = hard_steps(steps, fibre, skills);
    let mut planned = plan(
        materials,
        &WorkHistory::default(),
        &uses,
        skill,
        extra,
        bench,
    );
    if unfixed {
        planned.quality = moved(planned.quality, -1);
    }
    planned
}

/// What a checked process comes to for a crafter with `skills`, before the
/// server's rolls.
pub fn plan_process(process: &Process, processed: &Processed, skills: &Skills) -> Planned {
    let fibre = process
        .inputs
        .first()
        .and_then(|item| item.stock())
        .and_then(fibre_of);
    let materials = process.inputs.iter().copied();
    planned(
        process.steps,
        materials,
        fibre,
        processed.unfixed,
        process.bench,
        skills,
    )
}

/// What a checked making comes to for a crafter with `skills`.
pub fn plan_making(making: &Making, skills: &Skills) -> Planned {
    let fibre = making
        .cloth
        .first()
        .copied()
        .and_then(cloth_of)
        .and_then(fibre_of);
    let unfixed = bath(making.dyes).is_some_and(|(tint, _)| !tint.fixed);
    let materials = (making.cloth.iter().copied().chain(making.thread))
        .chain(making.fur)
        .chain(making.gold);
    planned(
        making.steps,
        materials,
        fibre,
        unfixed,
        making.bench,
        skills,
    )
}

/// The server's rolls on a plan (`craft::outcome`): `None` when it fails.
pub fn rolled(planned: &Planned, chance_roll: u32, luck_roll: u32) -> Option<Quality> {
    outcome(planned, chance_roll, luck_roll)
}
