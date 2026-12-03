//! A smithing process's chance and least quality, on the crafting rules'
//! sums (`craft`): the chance by the row's steps and the Smithing skill,
//! halved once more below the metal's level (owner: the note and a lower
//! chance), once more for a pattern beyond the product sub-skill, and for
//! folds past what Endurance allows; quality from the materials' least,
//! moved by the metal's hardening (a quench that holds, or cold work), every
//! step's general sub-skills and tools, 10% more at a Forge.

use super::{
    ENDURANCE, Hardening, OPTIONS, SMITHING, SmithStep, Step, hardening, metal_needs, quench_steps,
    work_hardened,
};
use crate::craft::{Draft, Planned, Quench, WorkHistory, chance, least_quality, moved, sub_root};
use crate::herb::{skill_percent, skill_value};
use crate::item::Quality;
use crate::material::Material;
use crate::skill::Skills;

/// Quality steps cold work gives copper, its alloys and the precious metals.
pub const COLD_WORK_STEPS: i32 = 1;
/// Folds a smith manages for each percent of Endurance ÷ this: 20 at 100%.
pub const ENDURANCE_PER_FOLD: u32 = 5;
/// Folds past those allowed that halve the chance once more.
pub const FOLDS_A_HALVING: u32 = 5;

/// The ∛ a step counts towards quality: its general sub-skills', the first
/// twice (it draws on it most), rounded down.
pub fn step_root(step: Step, skills: &Skills) -> u32 {
    match step.skills() {
        [one] => sub_root(skills, one),
        [first, second] => (2 * sub_root(skills, first) + sub_root(skills, second)) / 3,
        _ => 0,
    }
}

/// Quality steps from the metal itself: the quench's when Harden works a
/// metal it hardens, cold work's when the row leaves one work-hardened.
pub fn metal_steps(metal: Material, steps: &[Step], quench: Option<&Quench>) -> i32 {
    match hardening(metal) {
        Hardening::Quench if steps.contains(&Step::Harden) => quench.map_or(0, quench_steps),
        Hardening::ColdWork if work_hardened(metal, steps) => COLD_WORK_STEPS,
        _ => 0,
    }
}

/// Halvings of the chance for folds past those `skills`' Endurance allows.
pub fn fold_halvings(folds: u8, skills: &Skills) -> u32 {
    let allowed = skill_percent(skill_value(skills, ENDURANCE)) / ENDURANCE_PER_FOLD;
    u32::from(folds)
        .saturating_sub(allowed)
        .div_ceil(FOLDS_A_HALVING)
}

/// Halvings of the chance beyond the steps: one below the metal's Smithing
/// level, one for `draft` beyond its product sub-skill (`product`).
pub fn skill_halvings(metal: Material, draft: Option<(&Draft, &str)>, skills: &Skills) -> u32 {
    let smithing = skill_percent(skill_value(skills, SMITHING));
    let below = metal_needs(metal).is_some_and(|needs| smithing < u32::from(needs.skill));
    let beyond = draft.is_some_and(|(draft, product)| {
        draft.beyond_skill(&OPTIONS, skill_percent(skill_value(skills, product)))
    });
    u32::from(below) + u32::from(beyond)
}

/// Everything a process's plan rests on.
#[derive(Clone, Copy, Debug)]
pub struct Work<'a> {
    pub steps: &'a [SmithStep],
    pub metal: Material,
    /// The least quality of what goes in, moved by any steps of its own (a
    /// pattern weld's).
    pub materials: Quality,
    /// A work piece's history, or none for an ingot.
    pub before: &'a WorkHistory,
    pub quench: Option<&'a Quench>,
    /// The draft and its product sub-skill, when one is made.
    pub draft: Option<(&'a Draft, &'a str)>,
    pub folds: u8,
    /// At a Forge (10% better work).
    pub forge: bool,
}

/// What a checked process comes to for a smith with `skills`, before the
/// server's rolls (`craft::outcome`).
pub fn plan_smithing(work: &Work, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, SMITHING));
    let extra = skill_halvings(work.metal, work.draft, skills) + fold_halvings(work.folds, skills);
    let chance = chance(skill, work.steps.len() as u32, extra);
    let mut history = work.before.clone();
    for worked in work.steps {
        let root = step_root(worked.step, skills);
        history.add_step(worked.step.tool(), root, worked.quality);
    }
    let steps: Vec<Step> = work.steps.iter().map(|worked| worked.step).collect();
    let materials = moved(work.materials, metal_steps(work.metal, &steps, work.quench));
    let quality = least_quality(materials, chance, &history, work.forge);
    Planned {
        chance,
        history,
        quality,
    }
}
