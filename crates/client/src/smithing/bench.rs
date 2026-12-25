//! `Bench`: the row being built on the Smithing panel (its steps and what
//! is in each step's input boxes), the pattern loaded from the Patterns tab,
//! how many times two ingots are folded, how many runs, and whether it is
//! running.

use bevy::prelude::*;
use shared::craft::Draft;
use shared::craft::MOST_ORDER_STEPS;
use shared::id::Id;
use shared::item::Item;
use shared::smithing::Step;

use crate::craft_panel::Inputs;

/// What an input counts as on the bench (`limits::kind_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// An ingot of a metal, plain or pattern-welded.
    Ingot,
    /// A blank (a work piece) to finish.
    Blank,
    /// Kindling melted with iron into steel.
    Kindling,
    /// A bottle of brine, water, oil or a potion: the Harden step's quench.
    Quench,
    /// A key a new key is filed to (smithing plan PR 6).
    Key,
    /// A plank a whole weapon's handle is made of at Fit (PR 7).
    Wood,
    /// Leather wrapped round a handle at Fit, or making it (PR 7); plate's
    /// Strap parts (PR 8, leatherwork plan PR 5).
    Leather,
    /// Rivets for plate at Fit (PR 8).
    Rivets,
}

/// One step: a tool and the stacks put into its boxes.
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

/// The folds offered for a weld, in the Folds dropdown's order.
pub(super) const FOLDS: [u8; 9] = [1, 2, 4, 6, 8, 10, 15, 20, 30];

/// The row on the panel.
#[derive(Resource, Debug)]
pub(super) struct Bench {
    /// The panel's document while it is open.
    pub(super) document: Option<Entity>,
    pub(super) steps: Vec<Station>,
    /// The pattern loaded from the Patterns tab (Use), with its name: with
    /// one, an ingot is shaped into its blank or a blank finished into it;
    /// without, two ingots are welded or alloyed.
    pub(super) draft: Option<(Draft, String)>,
    /// How many times a weld is folded.
    pub(super) folds: u8,
    /// How many times to run it, 1 or more.
    pub(super) count: u32,
    pub(super) running: Option<Running>,
    /// Each step's seconds in the run under way, for the fill
    /// (`run::step_seconds`, kept at Start: what it works on is used up).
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
            folds: 10,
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

    /// The kinds of step in the row, in order.
    pub(super) fn kinds(&self) -> Vec<Step> {
        self.steps.iter().map(|station| station.step).collect()
    }

    /// Whether the row has a step of this kind.
    pub(super) fn has(&self, step: Step) -> bool {
        self.steps.iter().any(|station| station.step == step)
    }

    /// Takes every step out, with what was put in them, and the pattern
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

    /// Takes the step at `at` out, with what was put in it; the pattern goes
    /// with the last step, as it is shown among the first step's spaces.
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
