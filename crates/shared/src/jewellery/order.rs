//! What a jeweller asks the server for (jewellery plan PR 3): the steps in
//! their rows, the design made (none to cut a gem or reset one), what goes
//! into each row, the cut stones the Burnisher sets, the Lap's abrasive and
//! cut, and a potion for the last Burnisher; at the Jeweller's Bench or
//! Lapidary Wheel asked for, a town's virtual ones, or with what is carried;
//! run `count` times. The panel (PR 4) sends it as `ClientMessage::Jewellery`.

use serde::{Deserialize, Serialize};

use super::{Row, Tool};
use crate::craft::Draft;
use crate::id::Id;
use crate::item_form::Cut;

/// One jewellery order. Every item it names is carried, but the abrasive,
/// which may lie in the Lapidary Wheel's storage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JewelleryOrder {
    /// The steps' tools and rows, in order; the tools' qualities are found
    /// where the work is (`Inventory::jewel_tool`).
    pub steps: Vec<(Tool, Row)>,
    pub draft: Option<Draft>,
    /// The top row's piece and the bottom row's (`JewelWork::top`, `bottom`).
    pub top: Option<Id>,
    pub bottom: Option<Id>,
    /// Cut stones for the Burnisher to set, one item each.
    pub gems: Vec<Id>,
    pub abrasive: Option<Id>,
    pub cut: Option<Cut>,
    /// A bottle of a potion for the last Burnisher step, given back empty.
    pub potion: Option<Id>,
    /// A cell of the Jeweller's Bench, Lapidary Wheel or Forge to work at,
    /// which the player must face; `None` for a town's virtual benches, or
    /// carried tools only.
    pub bench: Option<(i64, i64)>,
    /// How many runs (at least 1).
    pub count: u32,
}

impl JewelleryOrder {
    /// Every carried item it names, in order (the abrasive apart).
    pub fn named(&self) -> Vec<Id> {
        (self.top.into_iter().chain(self.bottom))
            .chain(self.gems.iter().copied())
            .chain(self.potion)
            .collect()
    }
}
