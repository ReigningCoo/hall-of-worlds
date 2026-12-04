//! What a glassblower asks the server for (glass and pottery plan PR 4): a
//! melt (Sand and Lime by count, the flux, cullet and colourant by item) or
//! a blowing (a draft, its steps, the glass gathered from, perhaps a
//! mould), at the Glass Furnace asked for or a town's; run `count` times.
//! The panel (PR 5) sends it as `ClientMessage::Glassblow`.

use serde::{Deserialize, Serialize};

use super::Tool;
use crate::craft::Draft;
use crate::id::Id;

/// One glassblowing order. Every item it names is carried.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlassblowingOrder {
    pub job: GlassJob,
    /// A cell of the Glass Furnace to work at, which the player must face;
    /// `None` for a town's virtual one (by its Glassworks).
    pub bench: Option<(i64, i64)>,
    /// How many runs (at least 1).
    pub count: u32,
}

/// What a glassblowing order does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlassJob {
    /// Melts a batch in the Glass Pot into Glass stock (`Melt`).
    Melt {
        /// Sand and Lime items, taken from any carried stacks.
        sand: u32,
        lime: u32,
        /// Ash, Soda or a Lead ingot.
        flux: Option<Id>,
        /// Glass stock to melt down with it.
        cullet: Vec<Id>,
        /// A colourant's box, or a Gold ingot for ruby.
        colourant: Option<Id>,
    },
    /// Blows the draft from a piece of glass (`Blowing`).
    Blow {
        draft: Draft,
        /// The tools in order; their qualities are found where the work is
        /// (`Inventory::glass_tool`).
        steps: Vec<Tool>,
        glass: Id,
        mould: bool,
    },
}

impl GlassJob {
    /// Every carried item it names, in order.
    pub fn named(&self) -> Vec<Id> {
        match self {
            Self::Melt {
                flux,
                cullet,
                colourant,
                ..
            } => (flux.iter().chain(cullet).chain(colourant))
                .copied()
                .collect(),
            Self::Blow { glass, .. } => vec![*glass],
        }
    }
}
