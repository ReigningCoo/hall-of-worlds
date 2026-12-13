//! Setting a trap off (traps plan PR 2): what sets each trap or trigger off
//! and whether this creature, opening or fire does. A ground trap goes off
//! when a creature's centre enters its cell, if the creature is heavy enough
//! (a rat doesn't set off a pit); Levitate passes over what is stepped on;
//! those who know a snare or alarm is there walk over it; a trap a character
//! set never catches a player.

use super::{Mount, SetTrap, TrapPiece, Trigger};

/// A creature whose centre has just entered a trap's cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Passer {
    /// Its weight with all it carries, in grams.
    pub grams: u32,
    /// Levitating (the Levitate spell): over anything stepped on.
    pub levitating: bool,
    /// Knows the trap is there (found it, or its band set it).
    pub knows: bool,
    /// A player, whom characters' traps never catch.
    pub player: bool,
}

/// What might set a trap off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// A creature entering its cell (or crossing its line).
    Enters(Passer),
    /// Its door or chest opened or unlocked (`player`: by a player).
    Opens { player: bool },
    /// Fire reaching it: an arrow, a spell, a burning trap beside.
    Fire,
}

impl TrapPiece {
    /// How it is set off where it is set.
    pub const fn trigger(self, mount: Mount) -> Trigger {
        match self {
            Self::Device(device) => device.trigger(mount),
            Self::Trigger(trigger) => trigger.trigger(),
        }
    }

    /// The least weight, in grams, that sets it off by stepping or a line.
    pub const fn least_grams(self, mount: Mount) -> u32 {
        match self {
            Self::Device(device) => device.least_grams(mount),
            Self::Trigger(trigger) => trigger.least_grams(),
        }
    }

    /// Whether those who know it is there pass it safely (snares, alarms).
    pub const fn passed_by_knowing(self) -> bool {
        match self {
            Self::Device(device) => device.passed_by_knowing(),
            Self::Trigger(_) => false,
        }
    }
}

impl SetTrap {
    /// Whether `cause` sets it off, given whether it is ready now
    /// (`is_ready`, and not made safe by its sky: `is_safe_now`). Only its
    /// own trigger does: stepping or a line for those, opening for a door's
    /// or chest's, fire for a flaming trap (fire reaching any other trap is
    /// nothing to it, though it may work a heat catch).
    pub fn sets_off(&self, cause: Cause, ready: bool) -> bool {
        if !ready {
            return false;
        }
        let mount = self.at.mount();
        match (cause, self.piece.trigger(mount)) {
            (Cause::Enters(passer), trigger @ (Trigger::Step | Trigger::Line)) => {
                if passer.player && !self.catches_players() {
                    return false;
                }
                if passer.levitating && trigger == Trigger::Step {
                    return false;
                }
                if passer.knows && self.piece.passed_by_knowing() {
                    return false;
                }
                passer.grams >= self.piece.least_grams(mount)
            }
            (Cause::Opens { player }, Trigger::Open) => !player || self.catches_players(),
            (Cause::Fire, Trigger::Fire) => true,
            _ => false,
        }
    }
}
