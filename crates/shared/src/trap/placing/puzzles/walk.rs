//! A walk over a whole site's floors from the way in: every cell anyone can
//! reach on foot, going up and down its stairs, with some cells kept off
//! (puzzle traps not yet solved). Each cell's steps from the way in, for
//! ordering puzzles nearest the entrance first.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::PuzzleFloor;
use crate::dungeon::{Cell, Level};
use crate::movement::{Step, step_on_level};
use crate::site::Exit;

/// A cell of a floor: the floor's place in the list given, and the cell.
pub(super) type FloorCell = (usize, (i64, i64));

/// The floors made ready to walk: doors open but for secret and locked ones,
/// and where each staircase leads.
pub(super) struct SiteWalk {
    open: Vec<Level>,
    /// A staircase's cell and where it arrives.
    links: BTreeMap<FloorCell, FloorCell>,
    starts: Vec<FloorCell>,
}

impl SiteWalk {
    pub(super) fn new(floors: &[PuzzleFloor]) -> Self {
        let open = floors.iter().map(open_level).collect();
        let slot_of = |index: u32| floors.iter().position(|floor| floor.index == index);
        let mut links = BTreeMap::new();
        let mut starts = Vec::new();
        for (slot, floor) in floors.iter().enumerate() {
            starts.extend(floor.entrance.map(|at| (slot, at)));
            for stairs in floor.stairs {
                let here = (slot, (stairs.x, stairs.y));
                let Exit::Level(to) = stairs.to else {
                    starts.push(here);
                    continue;
                };
                let Some(there) = slot_of(to) else {
                    continue;
                };
                // The staircase back on the same cell (extra staircases are),
                // else the first one back.
                let back: Vec<(i64, i64)> = (floors[there].stairs.iter())
                    .filter(|other| other.to == Exit::Level(floor.index))
                    .map(|other| (other.x, other.y))
                    .collect();
                let arrive = (back.iter().find(|&&at| at == here.1))
                    .or_else(|| back.first())
                    .copied();
                if let Some(arrive) = arrive {
                    links.insert(here, (there, arrive));
                }
            }
        }
        Self {
            open,
            links,
            starts,
        }
    }

    /// Every cell reached from the way in without stepping on `blocked`,
    /// with its steps from the way in.
    pub(super) fn reach(&self, blocked: &BTreeSet<FloorCell>) -> BTreeMap<FloorCell, u32> {
        let mut found: BTreeMap<FloorCell, u32> = BTreeMap::new();
        let mut queue: VecDeque<FloorCell> = VecDeque::new();
        for &start in &self.starts {
            if !blocked.contains(&start) && !found.contains_key(&start) {
                found.insert(start, 0);
                queue.push_back(start);
            }
        }
        while let Some(at) = queue.pop_front() {
            let steps = found[&at] + 1;
            let mut next: Vec<FloorCell> = Vec::new();
            next.extend(self.links.get(&at).copied());
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let Some(step) = Step::new(dx, dy) else {
                        continue;
                    };
                    next.extend(step_on_level(&self.open[at.0], at.1, step).map(|to| (at.0, to)));
                }
            }
            for to in next {
                if !blocked.contains(&to) && !found.contains_key(&to) {
                    found.insert(to, steps);
                    queue.push_back(to);
                }
            }
        }
        found
    }

    /// How many floors each floor is from the one entered by (`None` if no
    /// stairs reach it).
    pub(super) fn depths(&self, floors: usize) -> Vec<Option<u32>> {
        let mut depth = vec![None; floors];
        let mut queue: VecDeque<usize> = VecDeque::new();
        for &(slot, _) in &self.starts {
            if depth[slot].is_none() {
                depth[slot] = Some(0);
                queue.push_back(slot);
            }
        }
        while let Some(slot) = queue.pop_front() {
            let next = depth[slot].map_or(0, |d| d + 1);
            for (&(from, _), &(to, _)) in &self.links {
                if from == slot && depth[to].is_none() {
                    depth[to] = Some(next);
                    queue.push_back(to);
                }
            }
        }
        depth
    }
}

/// A floor with its doors open, but its secret doors and locked ones shut,
/// as `door::reach_without` walks it.
fn open_level(floor: &PuzzleFloor) -> Level {
    let level = floor.level;
    let mut open = level.with_all_doors_open();
    let (min_x, min_y, width, height) = level.bounds();
    for y in min_y..min_y + height {
        for x in min_x..min_x + width {
            if level.cell(x, y) == Cell::SecretDoor || floor.locked.contains(&(x, y)) {
                open.set_swing(x, y, crate::door::Swing::Closed);
            }
        }
    }
    open
}
