//! `Bench`: the process being built on the Cooking panel: each row's source
//! (an intermediate to start from), the tool steps placed in the grid (a tall
//! one joining both rows) with what is put into each, a culture, how many
//! runs, and whether it is running.

use bevy::prelude::*;
use shared::cooking::{MOST_COLUMNS, MOST_ROWS, Planned, RecipeInput, Tool};
use shared::food::Rest;
use shared::id::Id;
use shared::item::Item;

use crate::craft_panel::Inputs;

/// The rows the panel shows: as many as the rules allow.
pub(super) const ROWS: usize = MOST_ROWS as usize;

/// What an input counts as in its step (`spaces::kind_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A raw food, counted in items.
    Food,
    /// Water, milk or honey, counted in millilitres.
    Liquid,
}

/// One step: its tool, its place in the grid, and what is put into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Station {
    pub(super) tool: Tool,
    pub(super) column: u8,
    /// Its top row.
    pub(super) row: u8,
    /// 1, or 2 when it joins both rows.
    pub(super) height: u8,
    /// Its input boxes: carried stacks of raw food, each with how many of
    /// it go in, and bottles, vessels or casks of water, milk or honey, each
    /// with how many millilitres (bottles in whole 100 ml).
    pub(super) inputs: Inputs<Kind>,
    /// Millilitres of the water faced.
    pub(super) faced: u32,
    /// What a recipe loaded by Make asks of this step (`ghosts`): whatever
    /// of it is not put in is drawn as a red ghost.
    pub(super) wanted: Vec<RecipeInput>,
}

impl Station {
    pub(super) fn new(tool: Tool, column: u8, row: u8) -> Self {
        Self {
            tool,
            column,
            row,
            height: 1,
            inputs: Inputs::default(),
            faced: 0,
            wanted: Vec::new(),
        }
    }

    /// The raw foods put in, with how many of each.
    pub(super) fn foods(&self) -> Vec<(Id, u32)> {
        (self.inputs.of(Kind::Food))
            .map(|i| (i.id, i.amount))
            .collect()
    }

    /// The liquids put in, with how many millilitres of each.
    pub(super) fn liquids(&self) -> Vec<(Id, u32)> {
        (self.inputs.of(Kind::Liquid))
            .map(|i| (i.id, i.amount))
            .collect()
    }

    /// Whether it covers the grid's place `(column, row)`.
    pub(super) fn covers(&self, column: u8, row: u8) -> bool {
        self.column == column && (self.row..self.row + self.height).contains(&row)
    }
}

/// A run under way (`craft_panel::Running`), with what one run makes.
pub(super) type Running = crate::craft_panel::Running<Planned>;

/// The process on the panel.
#[derive(Resource, Debug)]
pub(super) struct Bench {
    /// The panel's document while it is open.
    pub(super) document: Option<Entity>,
    /// Each row's intermediate to start from, carried or in the hearth's
    /// storage.
    pub(super) sources: [Option<Id>; ROWS],
    /// The kind of intermediate a recipe loaded by Make starts each row from.
    pub(super) wanted_sources: [Option<Rest>; ROWS],
    pub(super) steps: Vec<Station>,
    /// A carried culture (a Yeast item), used where an output ferments.
    pub(super) culture: Option<Id>,
    /// How many times to run it, 1 or more.
    pub(super) count: u32,
    pub(super) running: Option<Running>,
    /// What the last run made, shown in the product's frame until the
    /// process changes.
    pub(super) made: Option<Item>,
}

impl crate::connection::KeepsPanel for Bench {
    fn document(&self) -> Option<Entity> {
        self.document
    }
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            document: None,
            sources: [None; ROWS],
            wanted_sources: [None; ROWS],
            steps: Vec::new(),
            culture: None,
            count: 1,
            running: None,
            made: None,
        }
    }
}

impl Bench {
    pub(super) fn is_open(&self) -> bool {
        self.document.is_some()
    }

    pub(super) fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Takes every step out, with what was put in them, the rows' sources
    /// and the culture (Clear).
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.sources = [None; ROWS];
        self.wanted_sources = [None; ROWS];
        self.culture = None;
        self.made = None;
    }

    /// The step covering `(column, row)`, if any.
    pub(super) fn step_at(&self, column: u8, row: u8) -> Option<usize> {
        self.steps.iter().position(|s| s.covers(column, row))
    }

    /// Whether a step `height` tall can stand at `(column, row)`: inside the
    /// grid and over no other step than `except`.
    pub(super) fn free(&self, column: u8, row: u8, height: u8, except: Option<usize>) -> bool {
        if column >= MOST_COLUMNS || height == 0 || usize::from(row + height) > ROWS {
            return false;
        }
        (row..row + height).all(|r| {
            let at = self.step_at(column, r);
            at.is_none() || at == except
        })
    }

    /// The first column after every step in `row`.
    pub(super) fn row_end(&self, row: u8) -> u8 {
        let covering = self.steps.iter().filter(|s| s.covers(s.column, row));
        covering.map(|s| s.column + 1).max().unwrap_or(0)
    }

    /// The row's first step (the least column covering it): its source is
    /// shown with that step's spaces.
    pub(super) fn first_in_row(&self, row: u8) -> Option<usize> {
        (self.steps.iter().enumerate())
            .filter(|(_, s)| s.covers(s.column, row))
            .min_by_key(|(_, s)| s.column)
            .map(|(at, _)| at)
    }

    /// Forgets the source of a row left without steps, as it shows nowhere.
    fn forget_stepless_sources(&mut self) {
        for row in 0..ROWS as u8 {
            if self.first_in_row(row).is_none() {
                self.sources[usize::from(row)] = None;
            }
        }
    }

    /// The columns to show: one past the last used, at least 3.
    pub(super) fn columns_shown(&self) -> u8 {
        let used = self.steps.iter().map(|s| s.column + 1).max().unwrap_or(0);
        (used + 1).clamp(3, MOST_COLUMNS)
    }

    /// Adds a step of `tool` at the end of the top row (a click or tap).
    pub(super) fn add(&mut self, tool: Tool) -> bool {
        let column = self.row_end(0);
        self.place(tool, column, 0)
    }

    /// Puts a new step of `tool` at `(column, row)` if it is free.
    pub(super) fn place(&mut self, tool: Tool, column: u8, row: u8) -> bool {
        if !self.free(column, row, 1, None) {
            return false;
        }
        self.steps.push(Station::new(tool, column, row));
        self.made = None;
        true
    }

    /// Moves step `at` (with what is in it) to stand at `(column, row)` if
    /// there is room for it there; a join keeps both rows.
    pub(super) fn move_to(&mut self, at: usize, column: u8, row: u8) -> bool {
        let Some(height) = self.steps.get(at).map(|s| s.height) else {
            return false;
        };
        let row = if height > 1 { 0 } else { row };
        if !self.free(column, row, height, Some(at)) {
            return false;
        }
        let step = &mut self.steps[at];
        (step.column, step.row) = (column, row);
        self.made = None;
        self.forget_stepless_sources();
        true
    }

    /// Takes step `at` out, with what was put in it.
    pub(super) fn remove(&mut self, at: usize) {
        if at < self.steps.len() {
            self.steps.remove(at);
            self.made = None;
        }
        self.forget_stepless_sources();
    }

    /// Makes step `at` join both rows if the place above or below it is
    /// free, or a join one row again (keeping its top row).
    pub(super) fn toggle_join(&mut self, at: usize) -> bool {
        let Some(step) = self.steps.get(at) else {
            return false;
        };
        let (column, row) = (step.column, step.row);
        let (new_row, height) = if step.height > 1 {
            (row, 1)
        } else if self.free(column, row, 2, Some(at)) {
            (row, 2)
        } else if row > 0 && self.free(column, row - 1, 2, Some(at)) {
            (row - 1, 2)
        } else {
            return false;
        };
        let step = &mut self.steps[at];
        (step.row, step.height) = (new_row, height);
        self.made = None;
        self.forget_stepless_sources();
        true
    }

    /// Every stack named anywhere on it, with what one run uses of it:
    /// `(id, items, millilitres)`.
    pub(super) fn uses(&self) -> Vec<(Id, u32, u32)> {
        let mut uses: Vec<(Id, u32, u32)> = Vec::new();
        let mut add = |id: Id, count: u32, ml: u32| match uses.iter_mut().find(|u| u.0 == id) {
            Some(found) => (found.1, found.2) = (found.1 + count, found.2 + ml),
            None => uses.push((id, count, ml)),
        };
        for id in self.sources.iter().flatten() {
            add(*id, 1, 0);
        }
        for step in &self.steps {
            for input in &step.inputs.0 {
                match input.kind {
                    Kind::Food => add(input.id, input.amount, 0),
                    Kind::Liquid => add(input.id, 0, input.amount),
                }
            }
        }
        uses
    }

    /// Forgets stacks no longer there (used up, dropped, taken off the
    /// hearth): `there` says which still are.
    pub(super) fn keep_there(&mut self, there: impl Fn(Id) -> bool) {
        for source in &mut self.sources {
            if source.is_some_and(|id| !there(id)) {
                *source = None;
            }
        }
        if self.culture.is_some_and(|id| !there(id)) {
            self.culture = None;
        }
        for step in &mut self.steps {
            step.inputs.retain(&there);
        }
    }
}
