//! How a site's denizens meet its traps (traps plan PR 9): they know them
//! all. Snares and alarms they walk over; one with a lever or hole they make
//! safe as they come to it, and one locked by a key they carry they unlock
//! and lock again; the rest (pits, spikes, a heat catch they can't heat, the
//! sky's) they keep off, their routes going round as round a wall. A trap a
//! character set is a stranger's to them.

use super::{Cause, Mount, Passer, SafetyKind, SetTrap, Setter, Work};
use crate::id::Id;

/// What one of its site's denizens does about a trap in its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenizenWay {
    /// Walks over or past it: it never goes off for them.
    Passes,
    /// Works its safety this way, then passes.
    Works(Work),
    /// Keeps off it: never steps there by choice.
    Avoids,
    /// Not the site's: they know nothing of it.
    Stranger,
}

impl SetTrap {
    /// What a denizen does about it, carrying the keys `carries_key` says.
    pub fn denizen_way(&self, carries_key: impl Fn(Id) -> bool) -> DenizenWay {
        if self.setter != Setter::Site {
            return DenizenWay::Stranger;
        }
        if !matches!(self.at.mount(), Mount::Ground | Mount::Wall) || self.piece.passed_by_knowing()
        {
            return DenizenWay::Passes;
        }
        match self.safety.map(|safety| safety.kind) {
            Some(SafetyKind::Lever) => DenizenWay::Works(Work::Pull),
            Some(SafetyKind::Hole) => DenizenWay::Works(Work::Push),
            Some(SafetyKind::Lock(lock)) if carries_key(lock) => {
                DenizenWay::Works(Work::Turn(lock))
            }
            _ => DenizenWay::Avoids,
        }
    }

    /// Whether a denizen weighing `grams` (`levitating` or not) keeps off it
    /// now (`ready`: it can go off), carrying the keys `carries_key` says:
    /// only one it would set off.
    pub fn denizen_avoids(
        &self,
        (grams, levitating): (u32, bool),
        ready: bool,
        carries_key: impl Fn(Id) -> bool,
    ) -> bool {
        let passer = Passer {
            grams,
            levitating,
            knows: true,
            player: false,
        };
        self.denizen_way(carries_key) == DenizenWay::Avoids
            && self.sets_off(Cause::Enters(passer), ready)
    }
}
