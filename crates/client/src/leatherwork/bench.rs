//! `Bench`: the row being built on the Leatherwork panel (its steps and
//! what is in each step's input boxes), the template loaded from the
//! Templates tab, whether Ash makes Parchment, how many runs, and whether
//! it is running.

use bevy::prelude::*;
use shared::craft::Draft;
use shared::craft::MOST_ORDER_STEPS;
use shared::id::Id;
use shared::item::Item;
use shared::leatherwork::Tool;

use crate::craft_panel::Inputs;

/// A step on the row: one of the four tools, or the Tannery's Vat (a row
/// of the Vat alone tans a hide).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub(super) enum Step {
    Tool(Tool),
    Vat,
}

impl Step {
    /// Every step, in the top row's order: the four tools, then the Vat.
    pub(super) const ALL: [Step; 5] = [
        Step::Tool(Tool::RoundKnife),
        Step::Tool(Tool::Awl),
        Step::Tool(Tool::Last),
        Step::Tool(Tool::Stamps),
        Step::Vat,
    ];

    /// "Round Knife", ..., "Vat".
    pub(super) fn name(self) -> &'static str {
        match self {
            Step::Tool(tool) => tool.name(),
            Step::Vat => "Vat",
        }
    }

    /// Its place in `ALL`.
    pub(super) fn index(self) -> usize {
        match self {
            Step::Tool(tool) => tool.index(),
            Step::Vat => 4,
        }
    }

    /// The tool, if it is one.
    pub(super) fn tool(self) -> Option<Tool> {
        match self {
            Step::Tool(tool) => Some(tool),
            Step::Vat => None,
        }
    }
}

/// What an input counts as on the bench (`limits::kind_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A hide to tan.
    Hide,
    /// What goes in with a hide: bark, alum, salt, flour, an egg, ash, a
    /// brain or fat.
    Agent,
    /// A piece of leather stock.
    Leather,
    /// Thread stock or a sinew.
    Thread,
    /// Smithing's buckles and rivets.
    Metal,
    /// A bottle of fresh water, heated at the Last.
    Water,
    /// A bottle of oil or a potion: the Stamps' finish, or oil to tan in.
    Finish,
}

/// One step: a tool (or the Vat) and the stacks put into its boxes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Station {
    pub(super) step: Step,
    pub(super) inputs: Inputs<Kind>,
}

impl Station {
    pub(super) fn new(step: Step) -> Self {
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
    /// The template loaded from the Templates tab (Use), with its name.
    pub(super) draft: Option<(Draft, String)>,
    /// Ash makes Parchment rather than Rawhide.
    pub(super) parchment: bool,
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
            parchment: false,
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

    /// Whether the row tans: it has the Vat.
    pub(super) fn tans(&self) -> bool {
        self.steps.iter().any(|station| station.step == Step::Vat)
    }

    /// The row's tools, in order.
    pub(super) fn tools(&self) -> Vec<Tool> {
        (self.steps.iter())
            .filter_map(|station| station.step.tool())
            .collect()
    }

    /// Takes every step out, with what was put in them, and the template
    /// (Clear).
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.draft = None;
        self.made = None;
    }

    /// Puts a new step of this kind at `at` (at most the end).
    pub(super) fn insert(&mut self, at: usize, step: Step) {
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

    /// Takes the step at `at` out, with what was put in it; the template
    /// goes with the last step.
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
