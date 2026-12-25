//! `Bench`: the process being built on the Jewellery panel (its steps in two
//! rows with a join, and what is in each step's input boxes), the design
//! loaded from the Designs tab, the Lap's cut, how many runs, and whether
//! it is running. The rows themselves (placing, moving, joining) are
//! `lanes.rs`.

use bevy::prelude::*;
use shared::craft::Draft;
use shared::id::Id;
use shared::item::Item;
use shared::item_form::Cut;
use shared::jewellery::{Row, Tool};

use crate::craft_panel::Inputs;

/// What an input counts as on the bench (`limits::kind_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// An ingot, cast in the Crucible.
    Metal,
    /// A jewellery blank made before.
    Blank,
    /// A leather cord for a necklace's strand.
    Cord,
    /// A rough gem, cut at the Lap.
    Rough,
    /// A ring or necklace whose gems are reset.
    Piece,
    /// A cut stone to set.
    Gem,
    /// Emery or Diamond Dust for the Lap.
    Abrasive,
    /// A bottle of a potion for the last Burnisher.
    Potion,
}

impl Kind {
    /// Whether it is what a row works (one to a row).
    pub(super) fn is_piece(self) -> bool {
        matches!(
            self,
            Self::Metal | Self::Blank | Self::Cord | Self::Rough | Self::Piece
        )
    }
}

/// One step: a tool, where it stands, and the stacks put into its boxes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Station {
    pub(super) tool: Tool,
    /// `Row::Top` both before the join and after it.
    pub(super) row: Row,
    pub(super) inputs: Inputs<Kind>,
}

impl Station {
    pub(super) fn new(tool: Tool, row: Row) -> Self {
        Self {
            tool,
            row,
            inputs: Inputs::default(),
        }
    }
}

/// A run under way (`craft_panel::Running`), with what one run makes.
pub(super) type Running = crate::craft_panel::Running<Item>;

/// The process on the panel. Its steps are kept in the order they are
/// sent: the top row's before the join, the bottom row's, the join, and
/// the top row's after it (`lanes.rs` keeps them so).
#[derive(Resource, Debug)]
pub(super) struct Bench {
    /// The panel's document while it is open.
    pub(super) document: Option<Entity>,
    pub(super) steps: Vec<Station>,
    /// The design loaded from the Designs tab (Use), with its name.
    pub(super) draft: Option<(Draft, String)>,
    /// The cut the Lap gives.
    pub(super) cut: Cut,
    /// How many times to run it, 1 or more.
    pub(super) count: u32,
    pub(super) running: Option<Running>,
    /// Each step's seconds in the run under way, for the fill.
    pub(super) spans: Vec<u32>,
    /// What the last run made, shown in the end place until the steps
    /// change.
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
            cut: Cut::Cabochon,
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

    /// Whether some step has this tool.
    pub(super) fn has(&self, tool: Tool) -> bool {
        self.steps.iter().any(|station| station.tool == tool)
    }

    /// The steps' tools and rows, as the order sends them.
    pub(super) fn tools(&self) -> Vec<(Tool, Row)> {
        (self.steps.iter())
            .map(|station| (station.tool, station.row))
            .collect()
    }

    /// Takes every step out, with what was put in them, and the design
    /// (Clear).
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.draft = None;
        self.made = None;
    }

    /// The stacks counting as any of `kinds`, step by step, box by box.
    pub(super) fn all(&self, kinds: &[Kind]) -> Vec<Id> {
        (self.steps.iter())
            .flat_map(|station| station.inputs.0.iter())
            .filter(|input| kinds.contains(&input.kind))
            .map(|input| input.id)
            .collect()
    }

    /// The piece worked by `row` (`Row::Top` or `Row::Bottom`): the first
    /// in that row's steps before the join. A leather cord needs no steps of
    /// its own, so it is the top row's from the join's own box.
    pub(super) fn piece_of(&self, row: Row) -> Option<Id> {
        (self.steps.iter())
            .take_while(|station| station.row != Row::Join)
            .filter(|station| station.row == row)
            .flat_map(|station| station.inputs.0.iter())
            .find(|input| input.kind.is_piece())
            .map(|input| input.id)
            .or_else(|| self.cord().filter(|_| row == Row::Top))
    }

    /// The leather cord in the join's box, if any.
    fn cord(&self) -> Option<Id> {
        (self.steps.iter())
            .filter(|station| station.row == Row::Join)
            .flat_map(|station| station.inputs.0.iter())
            .find(|input| input.kind == Kind::Cord)
            .map(|input| input.id)
    }

    /// Forgets stacks no longer carried, or no longer what their boxes
    /// took them as.
    pub(super) fn keep_to_hand(&mut self, still: impl Fn(Id, Kind) -> bool) {
        for station in &mut self.steps {
            station.inputs.0.retain(|input| still(input.id, input.kind));
        }
    }
}
