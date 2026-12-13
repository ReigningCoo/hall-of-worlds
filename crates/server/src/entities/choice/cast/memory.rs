//! `CastMemory`: what a caster mob remembers of its own casting, kept on its
//! `Fight` and never saved.

use shared::id::Id;

/// When a caster mob next thinks of casting, when it last warded or blessed
/// its side, whom it last weakened and when, and whether its last turn was
/// a step back to keep its range.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CastMemory {
    pub(crate) next_think: u64,
    pub(crate) guarded_at: Option<u64>,
    pub(crate) weakened: Option<(Id, u64)>,
    pub(crate) stepped: bool,
}

impl CastMemory {
    /// Whether it warded or blessed within `ticks` before `tick`.
    pub(crate) fn guarded_since(&self, tick: u64, ticks: u64) -> bool {
        self.guarded_at
            .is_some_and(|at| tick.saturating_sub(at) < ticks)
    }

    /// Whether it weakened `who` within `ticks` before `tick`.
    pub(crate) fn weakened_since(&self, who: Id, tick: u64, ticks: u64) -> bool {
        self.weakened
            .is_some_and(|(id, at)| id == who && tick.saturating_sub(at) < ticks)
    }
}
