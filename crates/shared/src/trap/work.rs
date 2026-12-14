//! Working a safety (traps plan PR 2): pulling a lever, turning a key,
//! heating a heat catch, pushing something into a hole. Each makes its trap
//! safe for a time (`SafeFor::Seconds`) or until worked again
//! (`SafeFor::UntilUndone`, which working again undoes). A sky safety works
//! by itself (`Sky::holds`). A puzzle's parts are flipped on its trap
//! (`SetTrap::flip`, `puzzle.rs`).

use serde::{Deserialize, Serialize};

use super::{Safe, SafeFor, Safety, SafetyKind};
use crate::id::Id;

/// What someone does to a safety.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Work {
    /// Pulls it by hand.
    Pull,
    /// Turns a key (its `KeyForm::lock`).
    Turn(Id),
    /// Heats it with fire (a Fire spell, a torch).
    Heat,
    /// Pushes something into it: a stick, a dagger, an arrow.
    Push,
    /// Flips a puzzle's part, by its number (`SetTrap::flip`).
    Flip(u8),
}

/// Why working a safety did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkRefused {
    /// That isn't how this safety is worked (heating a lever).
    NotThatWay,
    /// A key for another lock.
    WrongKey,
    /// A sky safety: it works by itself.
    BySky,
    /// A puzzle's parts are flipped one at a time (`SetTrap::flip`).
    ByParts,
    /// A puzzle has no part of that number.
    NoSuchPart,
}

impl Work {
    /// Whether this works a safety of `kind`.
    pub fn works(self, kind: SafetyKind) -> Result<(), WorkRefused> {
        match (self, kind) {
            (_, SafetyKind::Sky(_)) => Err(WorkRefused::BySky),
            (Self::Pull, SafetyKind::Lever)
            | (Self::Heat, SafetyKind::HeatCatch)
            | (Self::Push, SafetyKind::Hole)
            | (Self::Flip(_), SafetyKind::Puzzle) => Ok(()),
            (Self::Turn(key), SafetyKind::Lock(lock)) if key == lock => Ok(()),
            (Self::Turn(_), SafetyKind::Lock(_)) => Err(WorkRefused::WrongKey),
            _ => Err(WorkRefused::NotThatWay),
        }
    }
}

impl Safety {
    /// What its trap's `safe` becomes when `work` is done to it at `now_ms`
    /// on the server's clock: safe for its time from now (heat again keeps
    /// a catch safe longer), or held until worked again, and armed by that.
    pub fn work(self, work: Work, safe: Safe, now_ms: u64) -> Result<Safe, WorkRefused> {
        work.works(self.kind)?;
        if matches!(work, Work::Flip(_)) {
            return Err(WorkRefused::ByParts);
        }
        Ok(match self.safe_for {
            SafeFor::Seconds(seconds) => Safe::Until(now_ms + u64::from(seconds) * 1000),
            SafeFor::UntilUndone => match safe {
                Safe::Held => Safe::Armed,
                _ => Safe::Held,
            },
        })
    }
}
