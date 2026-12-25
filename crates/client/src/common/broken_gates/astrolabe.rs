//! What the player's Astrolabe shows (`crate::astrolabe` keeps and draws it).

use bevy::prelude::*;
use shared::hall::{GateCode, GatePlace};
use shared::protocol::ChosenGate;

/// The address on the player's own Astrolabe: nobody else's is ever known.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Astrolabe {
    /// The runes along it; `None` until the server has said.
    pub code: Option<GateCode>,
    /// The gate they are the address of, as the server says it is now; `None`
    /// for runes that are no gate's.
    pub gate: Option<ChosenGate>,
}

impl Astrolabe {
    /// Set to a gate.
    pub fn at(gate: ChosenGate) -> Self {
        Self {
            code: Some(GatePlace::from_number(gate.place).code()),
            gate: Some(gate),
        }
    }
}
