//! What is saved of the void guards at a planet's dark gate, in `gates.ron`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The guards of the gate that went dark in `round`: which have fallen, so
/// that neither walking away nor a restart brings them back early.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardsSave {
    /// How many of the planet's gates had been relit before this one went dark.
    pub round: u32,
    /// How many quarters of a player they were last made against.
    #[serde(default)]
    pub against: u32,
    /// Those down (`dark_gate::Guards::post`'s slots), and the tick of gates'
    /// time each may come back from.
    #[serde(default)]
    pub fallen: BTreeMap<u32, u64>,
}
