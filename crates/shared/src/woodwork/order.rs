//! What a woodworker asks the server for (woodwork plan PR 3): a row of
//! tools, and either one processing step on a carried log or piece of wood
//! stock, or a making from a draft with its parts, finish and toast; at the
//! Workbench asked for, or with what is carried; run `count` times. The
//! panel (PR 4) sends it as `ClientMessage::Woodwork`.

use serde::{Deserialize, Serialize};

use super::{Blank, Tool};
use crate::cask::Toast;
use crate::craft::Draft;
use crate::id::Id;

/// What the row does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Work {
    /// One step processing a carried log (Saw, Froe) or a stave or billet
    /// (Drawknife): `processing`. `rive_into` is what a Froe rives a log into
    /// (Staves unless Billets).
    Process { input: Id, rive_into: Blank },
    /// A making from a draft (`Making`): the carried pieces of wood stock in
    /// its input boxes in order, Smithing's carried parts after them (PR 10),
    /// a carried bottle of oil or a potion as its finish (given back empty),
    /// and a cask's toast.
    Make {
        draft: Draft,
        parts: Vec<Id>,
        metal: Vec<Id>,
        finish: Option<Id>,
        toast: Toast,
    },
}

/// One woodworking order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WoodworkOrder {
    /// The row's tools, in order (one for processing).
    pub steps: Vec<Tool>,
    pub work: Work,
    /// A cell of the Workbench to work at, which the player must face (its
    /// tools used before carried ones, its Lathe); `None` for none, or a
    /// town's virtual one.
    pub bench: Option<(i64, i64)>,
    /// How many runs (at least 1).
    pub count: u32,
}
