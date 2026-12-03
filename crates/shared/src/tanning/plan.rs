//! A tanning's chance and least quality on the crafting rules' sums
//! (`craft`): one step, the Vat's (a bench's own tool, as the Lathe), the
//! chance by the Leatherwork skill, the hide's quality moved by the Tanning
//! sub-skill and the bench's 10% (always at a Tannery, real or a town's).
//! The work inside it counts as `WORK_STEPS` for quality, or one step would
//! never move it.

use super::{LEATHERWORK, TANNING};
use crate::craft::{Planned, WorkHistory, chance, least_quality, outcome, sub_root};
use crate::crafting_bench::Craft;
use crate::herb::{skill_percent, skill_value};
use crate::item::Quality;
use crate::skill::Skills;

/// The steps of work in a tanning (fleshing, liming, soaking) its quality
/// counts (Claude's first guess): a master tanner's hide comes out a step
/// better; the chance counts the one step.
pub const WORK_STEPS: u32 = 3;

/// What tanning a hide of `hide` quality comes to for a tanner with
/// `skills`, before the server's rolls.
pub fn plan_tanning(hide: Quality, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, LEATHERWORK));
    let chance = chance(skill, 1, 0);
    let mut history = WorkHistory::default();
    let root = sub_root(skills, TANNING);
    for _ in 0..WORK_STEPS {
        history.add_bench_step(Craft::Tannery, root);
    }
    let quality = least_quality(hide, chance, &history, true);
    Planned {
        chance,
        history,
        quality,
    }
}

/// The server's rolls on a plan (`craft::outcome`): `None` when the hide is
/// spoilt.
pub fn rolled(planned: &Planned, chance_roll: u32, luck_roll: u32) -> Option<Quality> {
    outcome(planned, chance_roll, luck_roll)
}
