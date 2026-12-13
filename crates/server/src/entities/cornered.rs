//! Cornered (mob combat abilities plan PR 2): a mob is cornered when no free
//! step takes it further from a threat, by straight distance. Archers
//! stepping back (`archer::step_back`) and fleeing mobs (`moves`, which may
//! then break out: `breakout`) both ask it.

use shared::dungeon::Level;
use shared::movement::Step;

use super::moves::step_allowed;
use super::{Mob, Taken};

/// The steps `mob` may take that leave it further from `from` than it is,
/// furthest first (ties in a fixed order).
pub(super) fn steps_away(mob: &Mob, level: &Level, from: (i64, i64), taken: &Taken) -> Vec<Step> {
    let apart = |(x, y): (i64, i64)| (x - from.0).pow(2) + (y - from.1).pow(2);
    let now = apart(mob.position);
    let mut steps: Vec<(i64, Step)> = (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)))
        .filter_map(|(dx, dy)| Step::new(dx, dy))
        .filter_map(|step| {
            let (to, _) = step_allowed(mob, level, step, taken)?;
            (apart(to) > now).then_some((apart(to), step))
        })
        .collect();
    steps.sort_by_key(|&(further, _)| std::cmp::Reverse(further));
    steps.into_iter().map(|(_, step)| step).collect()
}

/// Whether `mob` is cornered by someone at `from`: no step it may take leaves
/// it further from them.
pub(super) fn is_cornered(mob: &Mob, level: &Level, from: (i64, i64), taken: &Taken) -> bool {
    steps_away(mob, level, from, taken).is_empty()
}

#[cfg(test)]
pub(super) mod tests;
