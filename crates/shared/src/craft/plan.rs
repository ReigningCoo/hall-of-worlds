//! A process of tool steps planned for a preview and the server alike: its
//! chance (by the steps of this process), the history it leaves and its least
//! quality; then the server's rolls.

use super::{WorkHistory, chance, least_quality, luck_steps, moved, succeeds};
use crate::item::{ItemKind, Quality};

/// One step as worked: its tool, the ∛ of the tool's sub-skill
/// (`tool::sub_root`) and the tool's own quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepUse {
    pub tool: ItemKind,
    pub root: u32,
    pub quality: Option<Quality>,
}

/// What a process comes to before the rolls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    /// In hundredths of a percent (`CERTAIN` is 100%).
    pub chance: u32,
    /// Everything worked so far, this process's steps added.
    pub history: WorkHistory,
    /// What the preview shows: `quality::least_quality`.
    pub quality: Quality,
}

/// Plans `steps` on top of `before` (a work piece's history, or none), from
/// materials whose least quality is `materials`, for a crafter of the
/// craft's `skill_percent` with `extra` other halvings a craft adds (a draft
/// beyond the steps, say), at a bench or not.
pub fn plan(
    materials: Quality,
    before: &WorkHistory,
    steps: &[StepUse],
    skill_percent: u32,
    extra: u32,
    bench: bool,
) -> Planned {
    let chance = chance(skill_percent, steps.len() as u32, extra);
    let mut history = before.clone();
    for step in steps {
        history.add_step(step.tool, step.root, step.quality);
    }
    let quality = least_quality(materials, chance, &history, bench);
    Planned {
        chance,
        history,
        quality,
    }
}

/// The server's rolls (each 0 to `CERTAIN` − 1): `None` when the process
/// fails, else its quality with luck's steps added.
pub fn outcome(planned: &Planned, chance_roll: u32, luck_roll: u32) -> Option<Quality> {
    succeeds(planned.chance, chance_roll).then(|| moved(planned.quality, luck_steps(luck_roll)))
}
