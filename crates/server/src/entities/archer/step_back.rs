//! An archer stepping back from an enemy who has come close: a step to the
//! free neighbouring cell furthest from them, never nearer (`cornered`).

use shared::dungeon::Level;

use super::super::cornered::steps_away;
use super::super::moves::take_step;
use super::super::{Mob, Taken};

/// Steps `mob` away from someone at `from`: what it cost, or `None` if no
/// step takes it further (cornered).
pub(in super::super) fn step_back(
    mob: &mut Mob,
    level: &Level,
    from: (i64, i64),
    taken: &Taken,
) -> Option<u32> {
    let steps = steps_away(mob, level, from, taken);
    steps
        .into_iter()
        .find_map(|step| take_step(mob, level, Some(step), taken))
}
