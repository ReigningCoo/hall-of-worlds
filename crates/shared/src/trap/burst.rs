//! What a trap going off shows round it (traps plan PR 8): flames where oil
//! or pitch burns, a cloud of spores, the dust of a deadfall, as cells and a
//! time for the client to draw (`ServerMessage::TrapBurst`). Which cells a
//! trap reaching round its own catches (`area_cells`).

use serde::{Deserialize, Serialize};

use super::Device;
use super::harm::BURN_SECONDS;

/// What shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Burst {
    /// An explosion, then flames burning on.
    Fire,
    /// A cloud of spores.
    Spores,
    /// Dust from falling rocks or a log.
    Dust,
}

/// A trap's burst over these cells of the player's level, lasting `seconds`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrapBurst {
    pub cells: Vec<(i64, i64)>,
    pub burst: Burst,
    pub seconds: u16,
}

/// How long a gas trap's cloud shows, in seconds (Claude's first guess).
pub const CLOUD_SECONDS: u16 = 8;
/// How long a deadfall's dust shows, in seconds.
pub const DUST_SECONDS: u16 = 2;
/// How long fire takes to reach a flaming trap beside a burning one, in
/// milliseconds on the server's clock (Claude's first guess).
pub const SPREAD_MS: u64 = 1_000;

impl Device {
    /// What it shows on going off, and for how long, if anything.
    pub const fn burst(self) -> Option<(Burst, u16)> {
        match self {
            Self::Flaming(_) => Some((Burst::Fire, BURN_SECONDS as u16)),
            Self::Gas => Some((Burst::Spores, CLOUD_SECONDS)),
            Self::Deadfall => Some((Burst::Dust, DUST_SECONDS)),
            _ => None,
        }
    }
}

/// The cells within `area` of `cell` (its own when 0), row by row.
pub fn area_cells((x, y): (i32, i32), area: u8) -> Vec<(i32, i32)> {
    let reach = i32::from(area);
    (-reach..=reach)
        .flat_map(|dy| (-reach..=reach).map(move |dx| (x + dx, y + dy)))
        .collect()
}

/// Whether `other` is within `area` of `cell`.
pub fn in_area(cell: (i32, i32), area: u8, other: (i32, i32)) -> bool {
    let reach = i32::from(area);
    (other.0 - cell.0).abs() <= reach && (other.1 - cell.1).abs() <= reach
}
