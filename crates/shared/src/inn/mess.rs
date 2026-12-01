//! Mess left on the inn's floor by its patrons (inn folk plan PR 3): crumbs
//! or a spill on a cell, never items. The server keeps each instance's
//! ground floor's marks and sends them whole (`ServerMessage::InnMess`) when
//! they change; its cleaners clear them. The client draws each as a flat
//! decal on the ground.

use serde::{Deserialize, Serialize};

/// What was left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessKind {
    /// Crumbs and scraps of food, scattered.
    Crumbs,
    /// A spilt drink, a puddle.
    Spill,
}

/// One mark of mess on a floor cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessMark {
    pub at: (i64, i64),
    pub kind: MessKind,
    /// A number for how it looks (its shape, turn and colour), rolled when
    /// it was left.
    pub look: u16,
}
