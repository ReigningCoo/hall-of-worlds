//! A mob left out of its depth: on ice that thawed under it, in deep water it
//! neither swims nor flies over. It makes its own way to the nearest side it
//! can stand on, over the water and at a player's pace there
//! (`clearance::FLOUNDER_PER_MILLE`, wading counted too), before anything
//! else it was about.

use shared::clearance::FLOUNDER_PER_MILLE;
use shared::dungeon::{Cell, Level};
use shared::energy::site_step_cost;
use shared::movement::mob_can_stand_by;
use std::collections::{BTreeMap, VecDeque};

use super::{Mob, Population, Taken};

/// How far off the side is looked for, in cells.
const FURTHEST: i64 = 40;

/// The eight ways round, straight ones first.
const ROUND: [(i64, i64); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (-1, 1),
    (1, -1),
    (-1, -1),
];

/// Whether `mob` is in deep water it can't stand in.
pub(super) fn out_of_depth(mob: &Mob, level: &Level) -> bool {
    let (x, y) = mob.position;
    level.cell(x, y).is_deep_water() && !mob_can_stand_by(level, mob.mover().1, x, y)
}

/// `mob`, if out of its depth and with no blow on its way, moves a cell
/// towards the side: what that costs before the water slows it. `None` if it
/// isn't, or has nowhere to go.
pub(super) fn to_the_side(mob: &mut Mob, level: &Level, taken: &Taken) -> Option<u32> {
    if mob.fight.pending.is_some() || !out_of_depth(mob, level) {
        return None;
    }
    let from = mob.position;
    let next = towards_the_side(mob, level, taken)?;
    mob.put(next);
    Some(site_step_cost(from, next) * FLOUNDER_PER_MILLE / 1000)
}

/// The next cell on the shortest way over deep water to a free cell `mob` can
/// stand on.
fn towards_the_side(mob: &Mob, level: &Level, taken: &Taken) -> Option<(i64, i64)> {
    let start = mob.position;
    let footing = mob.mover().1;
    // Each cell reached, and the first step of the way there.
    let mut first = BTreeMap::from([(start, start)]);
    let mut open = VecDeque::from([start]);
    while let Some(at) = open.pop_front() {
        for (dx, dy) in ROUND {
            let to = (at.0 + dx, at.1 + dy);
            let far = (to.0 - start.0).abs().max((to.1 - start.1).abs()) > FURTHEST;
            if far || first.contains_key(&to) || taken.contains(&to) {
                continue;
            }
            let step = if at == start { to } else { first[&at] };
            if mob_can_stand_by(level, footing, to.0, to.1) {
                return Some(step);
            }
            if level.cell(to.0, to.1).is_deep_water() {
                first.insert(to, step);
                open.push_back(to);
            }
        }
    }
    None
}

impl Population {
    /// Water at a cell of its level, `was` before a spell froze it, is
    /// `wanted` now (`sites::sync_spell_marks`): ice, walked on, or what it
    /// was. A mob at rest there gets a turn, as it may be out of its depth.
    pub(super) fn set_frozen(
        &mut self,
        (x, y): (i64, i64),
        (was, wanted): (Cell, Cell),
        tick: u64,
    ) {
        let now = self.level.cell(x, y);
        if now == wanted || (now != was && now != Cell::Ice) {
            return;
        }
        self.level.set(x, y, wanted);
        if let Some(doors) = &mut self.doors {
            doors.open.set(x, y, wanted);
        }
        for mob in self.mobs.iter().filter(|mob| mob.position == (x, y)) {
            if !self.due.iter().any(|&(_, id)| id == mob.id) {
                self.due.insert((mob.next_due(tick), mob.id));
            }
        }
    }
}

#[cfg(test)]
mod tests;
