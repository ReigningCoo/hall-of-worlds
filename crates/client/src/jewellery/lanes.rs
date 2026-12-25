//! The two rows of steps (jewellery plan, as Cooking's): placing a step in
//! the top or bottom row, moving one, taking one out, and making a Blowpipe
//! or Pliers step the join over both rows (or a step again). The steps stay
//! in the order the rules take them (`shared::jewellery::split`): the top
//! row's before the join, the bottom row's, the join, then the top row's
//! after it. Where each is drawn is `Layout`.

use shared::craft::MOST_ORDER_STEPS;
use shared::jewellery::{JOINING_TOOLS, Row, Tool};

use super::bench::{Bench, Station};

/// Where a step is drawn: its column, its row (0 top, 1 bottom) and how
/// many rows tall (a join 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cell {
    pub(super) column: u8,
    pub(super) row: u8,
    pub(super) height: u8,
}

/// Where everything is drawn: each step's cell in order, and the empty
/// places where a new step goes at the end of the top row, and of the
/// bottom row (before the join).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Layout {
    pub(super) cells: Vec<Cell>,
    pub(super) top_end: u8,
    pub(super) bottom_end: u8,
    pub(super) columns: u8,
}

impl Bench {
    /// How many steps stand before the join in the top row and in the
    /// bottom row, and where the join is, if any.
    fn counts(&self) -> (usize, usize, Option<usize>) {
        let join = self.steps.iter().position(|s| s.row == Row::Join);
        let before = &self.steps[..join.unwrap_or(self.steps.len())];
        let top = before.iter().filter(|s| s.row == Row::Top).count();
        (top, before.len() - top, join)
    }

    /// Puts the steps back in the rules' order, keeping each row's.
    fn normalise(&mut self) {
        let join = self.steps.iter().position(|s| s.row == Row::Join);
        let steps = std::mem::take(&mut self.steps);
        let (before, after): (Vec<_>, Vec<_>) = (steps.into_iter().enumerate())
            .partition(|(at, s)| join.is_none_or(|join| *at < join) || s.row == Row::Bottom);
        let before: Vec<Station> = before.into_iter().map(|(_, s)| s).collect();
        let (tops, bottoms): (Vec<_>, Vec<_>) = before.into_iter().partition(|s| s.row == Row::Top);
        self.steps = tops
            .into_iter()
            .chain(bottoms)
            .chain(after.into_iter().map(|(_, s)| s))
            .collect();
    }

    /// Where step `n` of `row`'s drawn steps goes: in the top row they are
    /// its own before the join, the join and those after; in the bottom
    /// row its own and the join. `None` past the join in the bottom row.
    fn index_for(&self, (row, n): (Row, usize)) -> Option<(usize, Row)> {
        let (top, bottom, join) = self.counts();
        match row {
            Row::Top if n <= top || join.is_none() => Some((n.min(top), Row::Top)),
            Row::Top => Some((
                (top + bottom + 1 + (n - top - 1)).min(self.steps.len()),
                Row::Top,
            )),
            Row::Bottom if n <= bottom => Some((top + n, Row::Bottom)),
            _ => None,
        }
    }

    /// Puts a new step with `tool` `n`th in `row`'s drawn steps; whether it
    /// went in.
    pub(super) fn insert(&mut self, at: (Row, usize), tool: Tool) -> bool {
        if self.steps.len() >= MOST_ORDER_STEPS {
            return false;
        }
        let Some((index, row)) = self.index_for(at) else {
            return false;
        };
        self.steps.insert(index, Station::new(tool, row));
        self.made = None;
        true
    }

    /// Adds `tool` at the end of the top row (a click).
    pub(super) fn push(&mut self, tool: Tool) {
        let end = self.drawn_in(Row::Top);
        self.insert((Row::Top, end), tool);
    }

    /// How many steps are drawn in `row` (the join in both).
    pub(super) fn drawn_in(&self, row: Row) -> usize {
        let (_, bottom, join) = self.counts();
        let joined = usize::from(join.is_some());
        match row {
            Row::Bottom => bottom + joined,
            _ => self.steps.len() - bottom,
        }
    }

    /// Whether a step let go `n`th in `row`'s drawn steps, counted without
    /// `moving` (the step dragged, if it is one of these), goes at the
    /// row's end: in the bottom row, after its own steps and before the
    /// join, which nothing there goes past.
    pub(super) fn at_end(&self, (row, n): (Row, usize), moving: Option<usize>) -> bool {
        let moved = moving.and_then(|at| self.steps.get(at)).map(|s| s.row);
        match row {
            Row::Bottom => {
                let (_, bottom, _) = self.counts();
                n + usize::from(moved == Some(Row::Bottom)) == bottom
            }
            _ => {
                let without = matches!(moved, Some(Row::Top | Row::Join));
                n + usize::from(without) >= self.drawn_in(row)
            }
        }
    }

    /// Moves the step at `from` to be `n`th in `row`'s drawn steps (counted
    /// without it); a join moved becomes a plain step. Whether it moved.
    pub(super) fn shift(&mut self, from: usize, to: (Row, usize)) -> bool {
        if from >= self.steps.len() {
            return false;
        }
        let mut station = self.steps.remove(from);
        self.normalise();
        let Some((index, row)) = self.index_for(to) else {
            // Back where it was.
            self.steps.insert(from.min(self.steps.len()), station);
            self.normalise();
            return false;
        };
        station.row = row;
        self.steps.insert(index, station);
        self.normalise();
        self.made = None;
        true
    }

    /// Takes the step at `at` out, with what was put in it; the design goes
    /// with the last step.
    pub(super) fn remove(&mut self, at: usize) {
        if at < self.steps.len() {
            self.steps.remove(at);
            self.normalise();
            self.made = None;
        }
        if self.steps.is_empty() {
            self.draft = None;
        }
    }

    /// Makes a Blowpipe or Pliers step the join over both rows (the top
    /// row's steps after it working the joined piece), or the join a top
    /// row step again; whether it changed.
    pub(super) fn toggle_join(&mut self, at: usize) -> bool {
        let Some(station) = self.steps.get_mut(at) else {
            return false;
        };
        if station.row == Row::Join {
            station.row = Row::Top;
        } else if JOINING_TOOLS.contains(&station.tool)
            && !self.steps.iter().any(|s| s.row == Row::Join)
        {
            self.steps[at].row = Row::Join;
        } else {
            return false;
        }
        self.normalise();
        self.made = None;
        true
    }

    /// Where every step and empty place is drawn.
    pub(super) fn layout(&self) -> Layout {
        let (top, bottom, join) = self.counts();
        let join_column = (top.max(bottom + 1)) as u8;
        let cells = (self.steps.iter().enumerate())
            .map(|(at, station)| match (station.row, join) {
                (Row::Join, _) => Cell {
                    column: join_column,
                    row: 0,
                    height: 2,
                },
                (Row::Bottom, _) => Cell {
                    column: (at - top) as u8,
                    row: 1,
                    height: 1,
                },
                (Row::Top, Some(j)) if at > j => Cell {
                    column: join_column + (at - j) as u8,
                    row: 0,
                    height: 1,
                },
                (Row::Top, _) => Cell {
                    column: at as u8,
                    row: 0,
                    height: 1,
                },
            })
            .collect();
        let top_end = match join {
            Some(j) => join_column + (self.steps.len() - j) as u8,
            None => top as u8,
        };
        let bottom_end = bottom as u8;
        Layout {
            cells,
            top_end,
            bottom_end,
            columns: top_end.max(bottom_end) + 1,
        }
    }
}
