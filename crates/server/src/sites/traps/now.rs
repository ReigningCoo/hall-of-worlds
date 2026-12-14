//! Traps' time (traps plan PR 4): safeties and sequences go by the server's
//! clock in milliseconds, effects by action ticks, sky safeties by world
//! time. Pausing stops all three.

use shared::trap::SetTrap;

use crate::ServerWorld;

/// The times a trap goes by now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrapNow {
    /// The server's clock, in milliseconds.
    pub(crate) ms: u64,
    /// The action clock, for effects.
    pub(crate) tick: u64,
}

impl TrapNow {
    pub(crate) fn of(world: &ServerWorld) -> Self {
        Self {
            ms: (world.server_clock.seconds() * 1000.0).max(0.0) as u64,
            tick: world.action_clock.ticks(),
        }
    }
}

/// Whether `trap` can go off now: not spent, not made safe by a worked
/// safety or its sky.
pub(crate) fn is_ready(world: &ServerWorld, trap: &SetTrap, now: TrapNow) -> bool {
    let (sky, hours) = world.sky_now();
    trap.is_ready_now(now.ms, sky, hours)
}
