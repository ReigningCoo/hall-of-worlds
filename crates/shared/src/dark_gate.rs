//! Dark gates: on every planet one of the 8 World Gates is broken, the same
//! for everyone on a server. Relighting it from the planet's side starts about
//! an hour of recovery, and a day after it is restored another of them goes
//! dark.
//!
//! Only relighting changes anything, so the last `Relit` of a planet is all
//! there is to keep, and a planet nobody has touched keeps nothing: the rest
//! is worked out from it, the server's secret seed and the time
//! (`DarkGates`). See `docs/context/shared/dark_gate.md`.

mod guards;
mod planet;
mod recovery;
mod state;

pub use guards::{
    ARRIVE_FROM_GATE, FURTHEST_POST, GUARD_LEASH, GUARD_RETURNS_TICKS, Guards, PLAYER_QUARTERS,
    RELIGHT_REACH, RELIGHT_TICKS, ROUSED_LEASH, companion_quarters,
};
pub use planet::{DarkGates, Relit};
pub use recovery::{FULL_RECOVERY, LAST_RECOVERY};
pub use state::{GateState, PlanetGates};

use crate::energy::ACTION_TICKS_PER_SECOND;

const HOUR_TICKS: u64 = 60 * 60 * ACTION_TICKS_PER_SECOND as u64;
/// From relighting a gate to its being restored (owner: about an hour).
pub const RECOVERY_TICKS: u64 = HOUR_TICKS;
/// From a gate's being restored to another of its planet's going dark (owner).
pub const RESPITE_TICKS: u64 = 24 * HOUR_TICKS;

#[cfg(test)]
mod tests;
