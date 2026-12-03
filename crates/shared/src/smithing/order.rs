//! What a smith asks the server for (smithing plan PR 3): a row of steps and
//! what they work on: an ingot shaped into a draft's blank, a blank finished
//! into its item (a carried bottle as the Harden step's liquid), two ingots
//! welded and folded into a pattern-welded one, or metals melted together in
//! the Crucible; at the Forge asked for, a town's, or with what is carried;
//! run `count` times. The panel (PR 4) sends it as `ClientMessage::Smith`.

use serde::{Deserialize, Serialize};

use super::{Hilt, Step};
use crate::craft::Draft;
use crate::id::Id;

/// What the row works on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SmithWork {
    /// A carried ingot shaped into `draft`'s blank (a work piece): the
    /// first process.
    Shape { ingot: Id, draft: Draft },
    /// A carried blank finished into `draft`'s item: the second process,
    /// `quench` a carried bottle for its Harden step (given back empty),
    /// `copy` a carried key a new key is filed to (kept), `hilt` the
    /// carried plank and leather the Fit step makes a whole weapon's handle
    /// of (PR 7).
    Finish {
        piece: Id,
        draft: Draft,
        quench: Option<Id>,
        copy: Option<Id>,
        #[serde(default)]
        hilt: Hilt,
    },
    /// Two carried ingots welded and folded `folds` times into a
    /// pattern-welded ingot.
    Weld { a: Id, b: Id, folds: u8 },
    /// Melted together in the Crucible: two carried ingots into bronze or
    /// brass, or iron (`b` none) with carried kindling into steel.
    Alloy {
        a: Id,
        b: Option<Id>,
        kindling: Option<Id>,
    },
}

/// One smithing order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmithingOrder {
    /// The row's steps, in order.
    pub steps: Vec<Step>,
    pub work: SmithWork,
    /// A cell of the Forge to work at, which the player must face (its
    /// tools used before carried ones, its heat); `None` for none, or a
    /// town's virtual one.
    pub bench: Option<(i64, i64)>,
    /// How many runs (at least 1).
    pub count: u32,
}
