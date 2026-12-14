//! Safeties: what makes a set trap safe, so it can't go off, for a time or
//! for good, and whether one is safe now. Working them is the rules' (PR 2).

use serde::{Deserialize, Serialize};

use crate::id::Id;

/// How long a lever or hole keeps a trap safe unless set to stay so, in
/// seconds (first guess).
pub const HOLD_SECONDS: u16 = 30;
/// How long a heat catch keeps a trap safe after heating, in seconds.
pub const HEAT_SECONDS: u16 = 60;

/// When a sky safety keeps its trap safe, working by itself
/// (`shared::celestial`; suns and moons by their number there).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sky {
    /// Between these hours of the day, 0 to 23, `to` excluded; round
    /// midnight when `from` is later than `to`.
    Hours {
        from: u8,
        to: u8,
    },
    SunUp(u8),
    SunDown(u8),
    MoonUp(u8),
    MoonDown(u8),
}

/// What a safety is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SafetyKind {
    /// Pulled by hand.
    Lever,
    /// Turned by its key (`door::Lock`'s `id`, a key's `KeyForm::lock`).
    Lock(Id),
    /// Heated with fire, such as a Fire spell.
    HeatCatch,
    /// Something pushed into it: a stick, a dagger, an arrow.
    Hole,
    /// The time of day, a sun or a moon.
    Sky(Sky),
    /// 2 or 3 parts, each On or Off, all in their wanted states
    /// (`SetTrap::puzzle`, trap puzzles plan).
    Puzzle,
}

/// How long working a safety keeps its trap safe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SafeFor {
    Seconds(u16),
    /// Until worked again.
    UntilUndone,
}

/// A set trap's safety: what it is, where (a cell, a lever on a wall or a
/// hole within reach of the trap; a lock or sky safety's cell is the trap's
/// own) and how long it keeps the trap safe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Safety {
    pub kind: SafetyKind,
    pub at: (i32, i32),
    pub safe_for: SafeFor,
}

impl Safety {
    /// A safety of `kind` at `at` keeping the trap safe for the usual time:
    /// a lock's for good until locked again, a sky's whenever its time is.
    pub const fn new(kind: SafetyKind, at: (i32, i32)) -> Self {
        let safe_for = match kind {
            SafetyKind::Lever | SafetyKind::Hole => SafeFor::Seconds(HOLD_SECONDS),
            SafetyKind::HeatCatch => SafeFor::Seconds(HEAT_SECONDS),
            SafetyKind::Lock(_) | SafetyKind::Sky(_) | SafetyKind::Puzzle => SafeFor::UntilUndone,
        };
        Self { kind, at, safe_for }
    }
}

/// Whether a set trap is made safe by working its safety (a sky safety is
/// worked out from the time, never kept here).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Safe {
    /// It can go off.
    #[default]
    Armed,
    /// Safe until this time on the server's clock, in milliseconds.
    Until(u64),
    /// Safe until the safety is worked again.
    Held,
}

impl Safe {
    /// Whether it is safe at `now_ms` on the server's clock.
    pub const fn is_safe(self, now_ms: u64) -> bool {
        match self {
            Self::Armed => false,
            Self::Until(until) => now_ms < until,
            Self::Held => true,
        }
    }
}
