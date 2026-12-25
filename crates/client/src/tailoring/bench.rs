//! `Bench`: the row being built on the Tailoring panel (its steps and what
//! is in each step's input boxes), the design loaded from the Designs tab,
//! the Cards' combing and the loom's options, how many runs, and whether it
//! is running.

use bevy::prelude::*;
use shared::craft::Draft;
use shared::craft::MOST_ORDER_STEPS;
use shared::id::Id;
use shared::item::Item;
use shared::tailoring::{ClothAsk, Tool};

use crate::craft_panel::Inputs;

/// What an input counts as on the bench (`limits::kind_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Raw fibre, readied fibre or tow.
    Fibre,
    /// Thread stock.
    Thread,
    /// Cloth stock (felt and bands too).
    Cloth,
    /// Bottles of Dye for a Vat.
    Dye,
    /// A bottle of fresh water for a Vat: fulling or felt.
    Water,
    /// A bottle of a potion, bathed in last.
    Potion,
    /// Fur leather for a design's fur lining (tailoring plan PR 3b).
    Fur,
    /// A Gold Ingot for a design's gold thread.
    Gold,
}

/// One step: a tool and the stacks put into its boxes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Station {
    pub(super) tool: Tool,
    pub(super) inputs: Inputs<Kind>,
}

impl Station {
    pub(super) fn new(tool: Tool) -> Self {
        Self {
            tool,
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
    /// The design loaded from the Designs tab (Use), with its name.
    pub(super) draft: Option<(Draft, String)>,
    /// The Cards comb rather than card.
    pub(super) combed: bool,
    /// The loom's options.
    pub(super) cloth: ClothAsk,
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
            combed: false,
            cloth: ClothAsk::default(),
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

    /// The row's tools, in order.
    pub(super) fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|station| station.tool).collect()
    }

    /// Whether the row has this tool.
    pub(super) fn has(&self, tool: Tool) -> bool {
        self.steps.iter().any(|station| station.tool == tool)
    }

    /// Takes every step out, with what was put in them, and the design
    /// (Clear).
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.draft = None;
        self.made = None;
    }

    /// Puts a new step with this tool at `at` (at most the end).
    pub(super) fn insert(&mut self, at: usize, tool: Tool) {
        if self.steps.len() >= MOST_ORDER_STEPS {
            return;
        }
        let at = at.min(self.steps.len());
        self.steps.insert(at, Station::new(tool));
        self.made = None;
    }

    /// Moves the step at `from` to stand at `to` among the others (as
    /// counted before it was taken out).
    pub(super) fn shift(&mut self, from: usize, to: usize) {
        if from >= self.steps.len() {
            return;
        }
        let station = self.steps.remove(from);
        let to = if to > from { to - 1 } else { to };
        self.steps.insert(to.min(self.steps.len()), station);
        self.made = None;
    }

    /// Takes the step at `at` out, with what was put in it; the design goes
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

    /// The stacks counting as any of `kinds`, step by step, box by box.
    pub(super) fn all(&self, kinds: &[Kind]) -> Vec<Id> {
        (self.steps.iter())
            .flat_map(|station| station.inputs.0.iter())
            .filter(|input| kinds.contains(&input.kind))
            .map(|input| input.id)
            .collect()
    }

    /// Forgets stacks no longer carried, or no longer what their boxes
    /// took them as (a bottle of Dye emptied by a run).
    pub(super) fn keep_to_hand(&mut self, still: impl Fn(Id, Kind) -> bool) {
        for station in &mut self.steps {
            station.inputs.0.retain(|input| still(input.id, input.kind));
        }
    }
}
