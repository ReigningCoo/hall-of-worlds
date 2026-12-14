//! What going off leaves a trap like (traps plan PR 4): spent until set again
//! by hand, resetting itself a moment later, a volley of arrows fewer
//! (`ARROW_VOLLEY`), or as it was;
//! seen by all once its springing shows (an open pit, sprung spikes).

use super::{ARROW_VOLLEY, Reset, Safe, SetTrap, TrapPiece};

/// How long a trap that resets itself (spike plates, trapdoors, alarms)
/// takes to be ready again, in milliseconds on the server's clock (Claude's
/// first guess).
pub const REARM_MS: u64 = 3_000;

impl SetTrap {
    /// Changes it for having gone off at `now_ms`. A trap resetting itself is
    /// kept safe meanwhile (`Safe::Until`), as a worked safety would.
    pub fn went_off(&mut self, now_ms: u64) {
        let TrapPiece::Device(device) = self.piece else {
            // Tripwires and pressure plates only begin what they link to.
            return;
        };
        match device.reset() {
            Reset::Spent => self.spent = true,
            Reset::Itself => self.safe = Safe::Until(now_ms + REARM_MS),
            Reset::Ammo => {
                self.arrows = self.arrows.saturating_sub(ARROW_VOLLEY);
                self.spent = self.arrows == 0;
            }
            Reset::Stays => {}
        }
        if device.seen_once_sprung() {
            self.hidden = false;
        }
    }
}

#[cfg(test)]
mod tests;
