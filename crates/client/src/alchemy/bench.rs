//! `Bench`: the process being built on the panel (its source, its steps and
//! what is in each step's drop spaces, and what a loaded formula still
//! asks of each), how many runs, and whether it is running.

use bevy::prelude::*;
use shared::alchemy::MOST_FORMULA_STEPS;
use shared::alchemy::{Apparatus, Form, Planned, Wanted};
use shared::id::Id;
use shared::item::Item;

use crate::craft_panel::Inputs;

/// What an input counts as in its step (`limits::kind_in`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A Mortar's herb (or fungus used like one), one of each kind.
    Herb,
    /// A Mortar's bottle of oil or pure alcohol (none: a Paste).
    Solvent,
    /// An Alembic's bottle of a drink or pure alcohol fed in.
    Alcohol,
    /// A Filter's Powder.
    Powder,
    /// A Retort's solid.
    Solid,
    /// A Retort's 100 ml bottle of liquid (one stack may be listed again).
    Liquid,
}

/// One step: an apparatus and the carried stacks put into its boxes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Station {
    pub(super) apparatus: Apparatus,
    pub(super) inputs: Inputs<Kind>,
    /// What a formula loaded by the Codex's Make asks of it (`ghosts`).
    pub(super) wanted: Vec<Wanted>,
}

impl Station {
    pub(super) fn new(apparatus: Apparatus) -> Self {
        Self {
            apparatus,
            inputs: Inputs::default(),
            wanted: Vec::new(),
        }
    }

    /// The stacks counting as `kind`, in order.
    pub(super) fn all(&self, kind: Kind) -> Vec<Id> {
        self.inputs.of(kind).map(|input| input.id).collect()
    }

    /// The first stack counting as `kind`, if any.
    pub(super) fn one(&self, kind: Kind) -> Option<Id> {
        self.inputs.of(kind).next().map(|input| input.id)
    }
}

/// A run under way (`craft_panel::Running`), with what one run makes.
pub(super) type Running = crate::craft_panel::Running<Planned>;

/// The process on the panel.
#[derive(Resource, Debug)]
pub(super) struct Bench {
    /// The panel's document while it is open.
    pub(super) document: Option<Entity>,
    /// A carried Paste, Ointment or Powder to start from instead of a Mortar.
    pub(super) source: Option<Id>,
    pub(super) steps: Vec<Station>,
    /// How many times to run it, 1 or more.
    pub(super) count: u32,
    pub(super) running: Option<Running>,
    /// What the last run made, shown at the end of the last step until the
    /// process changes.
    pub(super) made: Option<Item>,
    /// The form of source a loaded formula asks for.
    pub(super) wanted_source: Option<Form>,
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
            source: None,
            steps: Vec::new(),
            count: 1,
            running: None,
            made: None,
            wanted_source: None,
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

    /// Takes every step out, with what was put in them (Clear).
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.source = None;
        self.wanted_source = None;
        self.made = None;
    }

    /// Puts a new step of this apparatus at `at` (at most the end).
    pub(super) fn insert(&mut self, at: usize, apparatus: Apparatus) {
        if self.steps.len() >= MOST_FORMULA_STEPS {
            return;
        }
        let at = at.min(self.steps.len());
        self.steps.insert(at, Station::new(apparatus));
        self.made = None;
    }

    /// Moves the step at `from` to stand at `to` among the others (as counted
    /// before it was taken out).
    pub(super) fn shift(&mut self, from: usize, to: usize) {
        if from >= self.steps.len() {
            return;
        }
        let station = self.steps.remove(from);
        let to = if to > from { to - 1 } else { to };
        self.steps.insert(to.min(self.steps.len()), station);
        self.made = None;
    }

    /// Takes the step at `at` out, with what was put in it; the source goes
    /// with the last step, as it is shown among the first step's spaces.
    pub(super) fn remove(&mut self, at: usize) {
        if at < self.steps.len() {
            self.steps.remove(at);
            self.made = None;
        }
        if self.steps.is_empty() {
            self.source = None;
            self.wanted_source = None;
        }
    }

    /// Every stack named anywhere on it.
    pub(super) fn stacks(&self) -> impl Iterator<Item = Id> + '_ {
        let steps = (self.steps.iter()).flat_map(|station| station.inputs.0.iter().map(|i| i.id));
        self.source.into_iter().chain(steps)
    }

    /// Forgets stacks no longer carried (used up, dropped).
    pub(super) fn keep_carried(&mut self, carried: impl Fn(Id) -> bool) {
        if self.source.is_some_and(|id| !carried(id)) {
            self.source = None;
        }
        for station in &mut self.steps {
            station.inputs.retain(&carried);
        }
    }
}
