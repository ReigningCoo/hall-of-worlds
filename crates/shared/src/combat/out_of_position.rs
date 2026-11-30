//! Out of position (weapon damage and armour plan PR 5, owner 2026-11-29): a
//! blow that landed outside the attacker's natural zone (on legs, or by a
//! full-reach lunge: `Hit::natural` false) leaves it open, its own Defence
//! lowered for a short time, as in fencing. The same for players and mobs; the
//! server keeps one per creature.

use super::Guard;
use crate::energy::ACTION_TICKS_PER_SECOND;

/// Its Defence while out of position, per mille: a quarter less. A first
/// guess, to tune with `cargo xtask fight`.
pub const OUT_OF_POSITION_DEFENCE: u64 = 750;

/// How long it lasts, in action ticks: 3 seconds. A first guess.
pub const OUT_OF_POSITION_TICKS: u64 = 3 * ACTION_TICKS_PER_SECOND as u64;

/// Until when a creature is out of position: never, by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutOfPosition {
    /// The action tick it is back in position at.
    pub until: u64,
}

impl OutOfPosition {
    /// After its own blow landed at `tick` (`natural`: `Hit::natural`): out of
    /// position for `OUT_OF_POSITION_TICKS` from then if it was off its zone; a
    /// natural one changes nothing (it is still out from an earlier one).
    pub fn after(&mut self, natural: bool, tick: u64) {
        if !natural {
            self.until = self.until.max(tick + OUT_OF_POSITION_TICKS);
        }
    }

    /// Whether it is out of position at `tick`.
    pub fn is_out(self, tick: u64) -> bool {
        tick < self.until
    }

    /// `guard` with its Defence lowered while out of position at `tick`.
    pub fn guard(self, guard: Guard, tick: u64) -> Guard {
        match self.is_out(tick) {
            true => Guard {
                defence: guard.defence * OUT_OF_POSITION_DEFENCE / 1000,
                ..guard
            },
            false => guard,
        }
    }
}
