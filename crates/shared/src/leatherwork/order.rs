//! What a leatherworker asks the server for (leatherwork plan PR 5): a
//! hide put into a Tannery's Vat with what goes in with it, or a row of
//! tools making a draft from carried leather; at the Tannery or
//! Leatherworker's Bench asked for, a town's, or (making) with what is
//! carried; run `count` times. The panel (PR 6) sends it as
//! `ClientMessage::Leatherwork`, and asks after a Vat with `VatAsk`.

use serde::{Deserialize, Serialize};

use super::Tool;
use crate::craft::Draft;
use crate::id::Id;

/// What the order does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeatherJob {
    /// A carried hide into the Vat with the carried stacks going in with it
    /// (`shared::tanning`), Parchment rather than Rawhide if asked. No
    /// steps.
    Tan {
        hide: Id,
        agents: Vec<Id>,
        parchment: bool,
    },
    /// A making from a draft (`Making`): the carried pieces of leather in
    /// its input boxes in order, the thread or sinew, Smithing's buckles
    /// and rivets, a carried bottle of water heated at the Last (given back
    /// empty), and a bottle of oil or a potion as the Stamps' finish (given
    /// back empty).
    Make {
        draft: Draft,
        leather: Vec<Id>,
        thread: Option<Id>,
        metal: Vec<Id>,
        water: Option<Id>,
        finish: Option<Id>,
    },
}

/// One leatherworking order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeatherworkOrder {
    /// The row's tools, in order (none to tan).
    pub steps: Vec<Tool>,
    pub job: LeatherJob,
    /// A cell of the Tannery (to tan) or Leatherworker's Bench (to make) to
    /// work at, which the player must face; `None` for a town's virtual one,
    /// or (making) carried tools only.
    pub bench: Option<(i64, i64)>,
    /// How many runs (at least 1).
    pub count: u32,
}

/// Asking after a Vat (`ClientMessage::Vat`): the Tannery faced at `bench`,
/// or `None` for the town's; answered with `ServerMessage::Vat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VatAsk {
    pub bench: Option<(i64, i64)>,
    /// Takes out every ready hide the player sees, as leather.
    pub take: bool,
}
