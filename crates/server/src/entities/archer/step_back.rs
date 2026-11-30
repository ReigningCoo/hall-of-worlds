//! An archer stepping back from an enemy who has come close: a step to the
//! free neighbouring cell furthest from them, never nearer.

use shared::dungeon::Level;
use shared::movement::Step;

use super::super::moves::take_step;
use super::super::{Mob, Taken};

/// Steps `mob` away from someone at `from`: what it cost, or `None` if no
/// step takes it further (cornered).
pub(super) fn step_back(
    mob: &mut Mob,
    level: &Level,
    from: (i64, i64),
    taken: &Taken,
) -> Option<u32> {
    let apart = |(x, y): (i64, i64)| (x - from.0).pow(2) + (y - from.1).pow(2);
    let (x, y) = mob.position;
    let now = apart((x, y));
    let mut steps: Vec<(i64, Step)> = (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)))
        .filter_map(|(dx, dy)| Some((apart((x + dx, y + dy)), Step::new(dx, dy)?)))
        .filter(|&(further, _)| further > now)
        .collect();
    // Furthest first; ties in a fixed order.
    steps.sort_by_key(|&(further, _)| std::cmp::Reverse(further));
    steps
        .into_iter()
        .find_map(|(_, step)| take_step(mob, level, Some(step), taken))
}
