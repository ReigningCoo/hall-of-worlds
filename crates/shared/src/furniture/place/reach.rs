//! The check that furniture never cuts anything off: while placing, every
//! piece counts as wall, and a piece is kept only if a 4-way fill (no jumps,
//! every door open) from each way in still reaches everything it reached
//! without that piece. Most pieces need no fill: the cells round them still
//! join each other close by (`joined`).

mod joined;
#[cfg(test)]
mod tests;

use crate::dungeon::Level;

/// Fills from each way into a level, over walkable cells not yet furnished.
pub(crate) struct Reach {
    min: (i64, i64),
    width: i64,
    height: i64,
    /// Walkable with every door open, and not furnished.
    open: Vec<bool>,
    starts: Vec<(i64, i64)>,
    /// For each start, the cells its fill reaches.
    reached: Vec<Vec<bool>>,
}

impl Reach {
    /// From `starts` (where people arrive: the entrance and stairs).
    pub(crate) fn new(level: &Level, starts: Vec<(i64, i64)>) -> Self {
        let doors_open = level.with_all_doors_open();
        let (min_x, min_y, width, height) = level.bounds();
        let open = (min_y..min_y + height)
            .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
            .map(|(x, y)| doors_open.is_walkable(x, y) && level.furniture_at(x, y).is_none())
            .collect();
        let mut reach = Self {
            min: (min_x, min_y),
            width,
            height,
            open,
            starts,
            reached: Vec::new(),
        };
        reach.reached = (0..reach.starts.len()).map(|i| reach.fill(i)).collect();
        reach
    }

    fn index(&self, (x, y): (i64, i64)) -> Option<usize> {
        let (col, row) = (x - self.min.0, y - self.min.1);
        ((0..self.width).contains(&col) && (0..self.height).contains(&row))
            .then(|| (row * self.width + col) as usize)
    }

    /// The cells start `which` reaches over open cells.
    fn fill(&self, which: usize) -> Vec<bool> {
        let mut reached = vec![false; self.open.len()];
        let mut queue = vec![self.starts[which]];
        while let Some((x, y)) = queue.pop() {
            let Some(i) = self.index((x, y)) else {
                continue;
            };
            if reached[i] || !self.open[i] {
                continue;
            }
            reached[i] = true;
            queue.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        reached
    }

    /// Whether `cells` could all be furnished without cutting anything off:
    /// if so, they now count as wall.
    pub(crate) fn take(&mut self, cells: &[(i64, i64)]) -> bool {
        let indices: Option<Vec<usize>> = cells.iter().map(|&cell| self.index(cell)).collect();
        let Some(indices) = indices else {
            return false;
        };
        if indices.iter().any(|&i| !self.open[i]) {
            return false;
        }
        for &i in &indices {
            self.open[i] = false;
        }
        let kept = (0..self.starts.len()).all(|which| self.still_reaches(which, &indices));
        for &i in &indices {
            self.open[i] = !kept;
            if kept {
                // All that changes, as nothing was cut off
                self.reached.iter_mut().for_each(|cells| cells[i] = false);
            }
        }
        kept
    }

    /// Whether start `which` still reaches all it did but the `taken` cells,
    /// which count as wall already.
    fn still_reaches(&self, which: usize, taken: &[usize]) -> bool {
        let before = &self.reached[which];
        if !taken.iter().any(|&i| before[i]) {
            return true;
        }
        let on_start = (self.index(self.starts[which])).is_some_and(|start| taken.contains(&start));
        if !on_start && self.joined_round(before, taken) {
            return true;
        }
        let after = self.fill(which);
        (before.iter().zip(&after))
            .enumerate()
            .all(|(i, (&was, &is))| !was || is || taken.contains(&i))
    }
}
