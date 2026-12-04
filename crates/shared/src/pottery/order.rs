//! What a potter asks the server for (glass and pottery plan PR 4): a
//! forming (a draft, its steps, the clay and Sand or Grog by count) at a
//! Potter's Wheel, or a firing (the draft, its steps, the Greenware and a
//! glaze) at a Kiln, real or a town's; run `count` times. The panel (PR 5)
//! sends it as `ClientMessage::Pottery`.

use serde::{Deserialize, Serialize};

use super::Tool;
use crate::craft::Draft;
use crate::id::Id;

/// One pottery order. Every item it names is carried.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PotteryOrder {
    pub draft: Draft,
    /// The tools in order; their qualities are found where the work is
    /// (`Inventory::pot_tool`).
    pub steps: Vec<Tool>,
    pub job: PotJob,
    /// A cell of the Potter's Wheel or Kiln to work at, which the player
    /// must face; `None` for a town's virtual ones (by its Potter).
    pub bench: Option<(i64, i64)>,
    /// How many runs (at least 1).
    pub count: u32,
}

/// What a pottery order does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PotJob {
    /// Throws the draft from a lump of clay into Greenware (`Forming`):
    /// Sand or Grog items taken from any carried stacks.
    Form { clay: Id, sand: u32, grog: u32 },
    /// Fires Greenware into the draft's pot (`Firing`), perhaps glazed: a
    /// Glaze pot, Ash or Salt, and a Copper Oxide for green lead.
    Fire {
        greenware: Id,
        glaze: Option<Id>,
        colourant: Option<Id>,
    },
}

impl PotJob {
    /// Every carried item it names, in order.
    pub fn named(&self) -> Vec<Id> {
        match self {
            Self::Form { clay, .. } => vec![*clay],
            Self::Fire {
                greenware,
                glaze,
                colourant,
            } => (std::iter::once(greenware).chain(glaze).chain(colourant))
                .copied()
                .collect(),
        }
    }
}
