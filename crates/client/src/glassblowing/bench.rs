//! `Bench`: the row being built on the Glassblowing panel (its steps and
//! what is in each step's input boxes), the form loaded from the Forms tab,
//! whether it is blown into a mould, how many runs, and whether it is
//! running.

use bevy::prelude::*;
use shared::craft::Draft;
use shared::craft::MOST_ORDER_STEPS;
use shared::glassblowing::Tool;
use shared::id::Id;
use shared::item::Item;

use crate::craft_panel::Inputs;

/// What an input counts as on the bench (`limits::kind_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Sand, melted with a flux.
    Sand,
    /// Lime, for soda glass.
    Lime,
    /// Ash, Soda or a Lead ingot.
    Flux,
    /// A colourant, or a Gold ingot for ruby.
    Colourant,
    /// Glass stock: cullet in a melt, the gather in a blowing.
    Glass,
}

/// One step: a tool and the stacks put into its boxes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Station {
    pub(super) step: Tool,
    pub(super) inputs: Inputs<Kind>,
}

impl Station {
    pub(super) fn new(step: Tool) -> Self {
        Self {
            step,
            inputs: Inputs::default(),
        }
    }
}

/// A run under way (`craft_panel::Running`), with what one run makes.
pub(super) type Running = crate::craft_panel::Running<Item>;

/// The row on the panel.
#[derive(Resource, Debug)]
pub(super) struct Bench {
    /// The panel's document while it is open.
    pub(super) document: Option<Entity>,
    pub(super) steps: Vec<Station>,
    /// The form loaded from the Forms tab (Use), with its name.
    pub(super) draft: Option<(Draft, String)>,
    /// Blown into a mould: no Jacks needed, a step plainer.
    pub(super) mould: bool,
    /// How many times to run it, 1 or more.
    pub(super) count: u32,
    pub(super) running: Option<Running>,
    /// Each step's seconds in the run under way, for the fill.
    pub(super) spans: Vec<u32>,
    /// What the last run made, shown after the last step until the row
    /// changes.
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
            steps: Vec::new(),
            draft: None,
            mould: false,
            count: 1,
            running: None,
            spans: Vec::new(),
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

    /// Whether the row melts: it has the Glass Pot.
    pub(super) fn melts(&self) -> bool {
        self.steps
            .iter()
            .any(|station| station.step == Tool::GlassPot)
    }

    /// The row's tools, in order.
    pub(super) fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|station| station.step).collect()
    }

    /// Takes every step out, with what was put in them, and the form
    /// (Clear).
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.draft = None;
        self.made = None;
    }

    /// Puts a new step of this kind at `at` (at most the end).
    pub(super) fn insert(&mut self, at: usize, step: Tool) {
        if self.steps.len() >= MOST_ORDER_STEPS {
            return;
        }
        let at = at.min(self.steps.len());
        self.steps.insert(at, Station::new(step));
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

    /// Takes the step at `at` out, with what was put in it; the form goes
    /// with the last step.
    pub(super) fn remove(&mut self, at: usize) {
        if at < self.steps.len() {
            self.steps.remove(at);
            self.made = None;
        }
        if self.steps.is_empty() {
            self.draft = None;
        }
    }

    /// The stacks counting as `kind`, step by step, box by box.
    pub(super) fn all(&self, kind: Kind) -> Vec<Id> {
        (self.steps.iter())
            .flat_map(|station| station.inputs.of(kind).map(|input| input.id))
            .collect()
    }

    /// Every stack named anywhere on it.
    pub(super) fn stacks(&self) -> impl Iterator<Item = Id> + '_ {
        (self.steps.iter()).flat_map(|station| station.inputs.0.iter().map(|i| i.id))
    }

    /// Forgets stacks no longer carried.
    pub(super) fn keep_to_hand(&mut self, to_hand: impl Fn(Id) -> bool) {
        for station in &mut self.steps {
            station.inputs.retain(&to_hand);
        }
    }
}
