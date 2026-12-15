//! A distance map flooded only as far as it has been asked for, and carried
//! on when asked for more: mobs after a goal close by don't pay for a whole
//! level (a wilderness window is tens of thousands of cells).

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use super::distance_map::Queue;
use super::{DIRECTIONS, DistanceMap};
use crate::clearance::Footing;
use crate::creature::Size;
use crate::dungeon::Level;
use crate::movement::{Step, mob_can_stand_by, mob_step_sized_by};

/// A `DistanceMap` being flooded out from its goal, cheapest cells first.
/// Every cell taken off the queue has its final cost, so once a cell is
/// settled (`reach`), so is every cell cheaper than it: enough for
/// `DistanceMap::towards` from there. Always resumed on the same level.
#[derive(Clone, Debug)]
pub struct Flood {
    map: DistanceMap,
    queue: Queue,
    avoid: BTreeSet<(i64, i64)>,
    /// Whether each cell's final cost is known, by the map's index.
    settled: Vec<bool>,
}

impl Flood {
    /// Begins at `goal` (as `DistanceMap::sized_avoiding_by`), nothing
    /// flooded yet.
    pub fn new(
        level: &Level,
        mover: (Size, Footing),
        goal: (i64, i64),
        avoid: &BTreeSet<(i64, i64)>,
    ) -> Self {
        let mut map = DistanceMap::empty(level, mover);
        let mut queue = BinaryHeap::new();
        if map.set(goal, 0) {
            queue.push(Reverse((0, goal)));
            map.shore(level, goal, &mut queue);
        }
        Self {
            queue,
            avoid: avoid.clone(),
            settled: vec![false; map.len()],
            map,
        }
    }

    /// Floods on until `cell` is settled (or everything is, if it can't be
    /// reached), and gives the map: right for `towards` from `cell`.
    pub fn reach(&mut self, level: &Level, cell: (i64, i64)) -> &DistanceMap {
        let Some(index) = self.map.index(cell) else {
            return self.finish(level);
        };
        while !self.settled[index] && self.next(level) {}
        &self.map
    }

    /// Floods on until `cell`, every cell next to it and every cell a step
    /// from it lands on are settled (those a mob could stand on: no other
    /// ever gets a cost), and gives the map: right for `away` from `cell`,
    /// and for any of those cells' costs.
    pub fn reach_around(&mut self, level: &Level, cell: (i64, i64)) -> &DistanceMap {
        let (size, footing) = self.map.mover();
        let next_to = DIRECTIONS
            .iter()
            .map(|&(dx, dy)| (cell.0 + dx, cell.1 + dy));
        let landings = DIRECTIONS.iter().filter_map(|&(dx, dy)| {
            let step = Step::new(dx, dy)?;
            mob_step_sized_by(level, size, footing, cell, step).map(|(to, _)| to)
        });
        let wanted: Vec<(i64, i64)> = std::iter::once(cell)
            .chain(next_to)
            .chain(landings)
            .filter(|&at| {
                at == cell
                    || (mob_can_stand_by(level, footing, at.0, at.1) && !self.avoid.contains(&at))
            })
            .collect();
        for at in wanted {
            self.reach(level, at);
        }
        &self.map
    }

    /// Floods everything, as `DistanceMap::sized_avoiding_by` does.
    pub fn finish(&mut self, level: &Level) -> &DistanceMap {
        while self.next(level) {}
        &self.map
    }

    /// The map as far as it has been flooded.
    pub fn into_map(self) -> DistanceMap {
        self.map
    }

    /// Settles the next cheapest cell; `false` once nothing is left.
    fn next(&mut self, level: &Level) -> bool {
        while let Some(Reverse((cost, cell))) = self.queue.pop() {
            if self.map.cost(cell).is_some_and(|known| known < cost) {
                continue;
            }
            if let Some(index) = self.map.index(cell) {
                self.settled[index] = true;
            }
            self.map
                .spread(level, &self.avoid, (cost, cell), &mut self.queue);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests;
