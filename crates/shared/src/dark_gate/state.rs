//! How gates are now.

use serde::{Deserialize, Serialize};

/// How one gate is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateState {
    Working,
    Dark,
    /// Relit, with this much of it back, in thousandths: at most
    /// `LAST_RECOVERY` until the moment it is `Working`.
    Recovering {
        share: u32,
    },
}

/// How a planet's gates are: at most one of them is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanetGates {
    /// This entrance is dark.
    Dark(u8),
    /// This entrance is coming back, by `share` as in `GateState`.
    Recovering { entrance: u8, share: u32 },
    /// The last one relit is restored, and the next isn't dark yet.
    AllWorking,
}

impl PlanetGates {
    /// How this entrance's gate is.
    pub fn state(self, entrance: u8) -> GateState {
        match self {
            Self::Dark(dark) if dark == entrance => GateState::Dark,
            Self::Recovering {
                entrance: at,
                share,
            } if at == entrance => GateState::Recovering { share },
            _ => GateState::Working,
        }
    }
}
