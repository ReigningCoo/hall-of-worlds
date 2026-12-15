//! How many steps every cell is from a start, up to a limit.

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use super::DIRECTIONS;
use super::flood::Flood;
use crate::clearance::Footing;
use crate::creature::Size;
use crate::dungeon::Level;
use crate::movement::{Step, mob_can_stand_by, mob_step_sized_by, step_cost};

/// How long it takes to reach one goal from everywhere on a level, in
/// `movement::step_cost` units: for many mobs after one target, sharing the work.
/// By the mobs' rules for one size (`movement::mob_step_sized`): never over a
/// World Gate, and through only what that size fits, slower where it squeezes;
/// under closed doors for a slime (`Footing::Seeps`, `sized_avoiding_by`).
/// The cells still to flood out from, cheapest first.
pub(super) type Queue = BinaryHeap<Reverse<(u32, (i64, i64))>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DistanceMap {
    size: Size,
    footing: Footing,
    min: (i64, i64),
    width: i64,
    height: i64,
    costs: Vec<u32>,
}

impl DistanceMap {
    /// Flooded out from `goal` over legal steps, for a Medium mob.
    pub fn to(level: &Level, goal: (i64, i64)) -> Self {
        Self::sized(level, Size::Medium, goal)
    }

    /// Flooded out from `goal` over legal steps for a mob of `size`.
    pub fn sized(level: &Level, size: Size, goal: (i64, i64)) -> Self {
        Self::sized_avoiding(level, size, goal, &BTreeSet::new())
    }

    /// The same, never through a cell of `avoid` (a denizen's own traps:
    /// jumped over, never stood on), though the goal may be one.
    pub fn sized_avoiding(
        level: &Level,
        size: Size,
        goal: (i64, i64),
        avoid: &BTreeSet<(i64, i64)>,
    ) -> Self {
        Self::sized_avoiding_by(level, (size, Footing::Walks), goal, avoid)
    }

    /// The same for a mob standing on `footing` (`mob::kind_footing`).
    pub fn sized_avoiding_by(
        level: &Level,
        mover: (Size, Footing),
        goal: (i64, i64),
        avoid: &BTreeSet<(i64, i64)>,
    ) -> Self {
        let mut flood = Flood::new(level, mover, goal, avoid);
        flood.finish(level);
        flood.into_map()
    }

    /// Nothing reached yet: every cell `u32::MAX`.
    pub(super) fn empty(level: &Level, (size, footing): (Size, Footing)) -> Self {
        let (min_x, min_y, width, height) = level.bounds();
        Self {
            size,
            footing,
            min: (min_x, min_y),
            width,
            height,
            costs: vec![u32::MAX; (width * height) as usize],
        }
    }

    /// Floods one cell further out from `cell`, reached at `cost`: every
    /// cell a legal step onto it comes from gets its cost, if cheaper.
    pub(super) fn spread(
        &mut self,
        level: &Level,
        avoid: &BTreeSet<(i64, i64)>,
        (cost, cell): (u32, (i64, i64)),
        queue: &mut Queue,
    ) {
        // Whoever can step here, from one cell off or a jump away.
        for (dx, dy) in DIRECTIONS {
            for reach in [1, 2] {
                let from = (cell.0 - dx * reach, cell.1 - dy * reach);
                let step = Step::new(dx, dy).expect("a direction is a step");
                if !mob_can_stand_by(level, self.footing, from.0, from.1) || avoid.contains(&from) {
                    continue;
                }
                let Some((to, squeeze)) =
                    mob_step_sized_by(level, self.size, self.footing, from, step)
                else {
                    continue;
                };
                if to != cell {
                    continue;
                }
                // Half the step over each cell, dearer over furniture
                // and felled trees growing back.
                let furniture = level.move_cost_per_mille(from.0, from.1)
                    + level.move_cost_per_mille(cell.0, cell.1);
                let price = step_cost(from, cell) * squeeze / 1000 * furniture / 2000;
                let total = cost + price;
                if let Some(index) = self.index(from)
                    && total < self.costs[index]
                {
                    self.costs[index] = total;
                    queue.push(Reverse((total, from)));
                }
            }
        }
    }

    /// Sets a cell's cost, if it is on the level.
    pub(super) fn set(&mut self, cell: (i64, i64), cost: u32) -> bool {
        let Some(index) = self.index(cell) else {
            return false;
        };
        self.costs[index] = cost;
        true
    }

    /// For a fish (`Footing::Aquatic`) after someone on land, whom no swim
    /// reaches: the water beside them, as far as a step to them, so a fish
    /// can still come up to the bank or swim off from it.
    pub(super) fn shore(&mut self, level: &Level, goal: (i64, i64), queue: &mut Queue) {
        if self.footing != Footing::Aquatic || mob_can_stand_by(level, self.footing, goal.0, goal.1)
        {
            return;
        }
        for (dx, dy) in DIRECTIONS {
            let water = (goal.0 + dx, goal.1 + dy);
            if !mob_can_stand_by(level, self.footing, water.0, water.1) {
                continue;
            }
            let cost = step_cost(water, goal);
            if let Some(index) = self.index(water) {
                self.costs[index] = cost;
                queue.push(Reverse((cost, water)));
            }
        }
    }

    /// The size and footing it was flooded for.
    pub(super) fn mover(&self) -> (Size, Footing) {
        (self.size, self.footing)
    }

    /// How many cells it covers.
    pub(super) fn len(&self) -> usize {
        self.costs.len()
    }

    pub(super) fn index(&self, (x, y): (i64, i64)) -> Option<usize> {
        let (col, row) = (x - self.min.0, y - self.min.1);
        ((0..self.width).contains(&col) && (0..self.height).contains(&row))
            .then(|| (row * self.width + col) as usize)
    }

    /// How long it takes from here: `None` if the goal can't be reached.
    pub fn cost(&self, cell: (i64, i64)) -> Option<u32> {
        let cost = self.costs[self.index(cell)?];
        (cost != u32::MAX).then_some(cost)
    }

    /// The legal step onto a `free` cell that leads to where it costs the least, if
    /// any is nearer than here.
    pub fn towards(
        &self,
        level: &Level,
        from: (i64, i64),
        free: impl Fn((i64, i64)) -> bool,
    ) -> Option<Step> {
        let here = self.cost(from).unwrap_or(u32::MAX);
        self.best_step(level, from, free, |cost| (cost < here).then_some(cost))
    }

    /// The legal step onto a `free` cell that leads furthest from the goal, if any
    /// is further than here. Somewhere the goal can't be reached from is furthest.
    pub fn away(
        &self,
        level: &Level,
        from: (i64, i64),
        free: impl Fn((i64, i64)) -> bool,
    ) -> Option<Step> {
        let here = self.cost(from).unwrap_or(u32::MAX);
        self.best_step(level, from, free, |cost| {
            (cost > here).then_some(u32::MAX - cost)
        })
    }

    /// The step whose landing scores lowest. A step that scores `None` isn't taken.
    fn best_step(
        &self,
        level: &Level,
        from: (i64, i64),
        free: impl Fn((i64, i64)) -> bool,
        score: impl Fn(u32) -> Option<u32>,
    ) -> Option<Step> {
        DIRECTIONS
            .iter()
            .filter_map(|&(dx, dy)| {
                let step = Step::new(dx, dy)?;
                let (to, _) = mob_step_sized_by(level, self.size, self.footing, from, step)?;
                if !free(to) {
                    return None;
                }
                Some((score(self.cost(to).unwrap_or(u32::MAX))?, step))
            })
            .min_by_key(|&(score, _)| score)
            .map(|(_, step)| step)
    }
}
