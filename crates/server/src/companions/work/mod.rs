//! Hirelings working at a craft for their owner (companions' home plan
//! PR 11): asked from a craft panel's Worker dropdown (`ask.rs`), each run
//! checked and done by the craft's own rules with the hireling's hands
//! (`hands.rs`, `connections::hands::Hands`): cooking (`cook.rs`) and
//! repair (`repair.rs`), ticked by `run.rs`. On its owner's level it walks
//! to what it works at first (`entities::companion::work`); kept or waiting
//! at The Way Inn it works where it is. Work is never saved.

mod ask;
mod cook;
mod hands;
mod keep;
mod repair;
mod run;

use shared::companion::{Work, Working};

pub(crate) use ask::{ask_work, stop_work};
pub(super) use keep::keep_worked;
pub(super) use run::work_for_owner;

/// A hireling's work under way.
#[derive(Clone, Debug)]
pub(crate) struct Job {
    work: Work,
    /// Runs still to do, the one under way among them.
    runs_left: u32,
    /// The tick the run under way lands, once begun.
    lands: Option<u64>,
    /// The tick it was asked, for giving up getting there.
    since: u64,
    /// What its owner was last told of it.
    told: Option<Working>,
}

#[cfg(test)]
mod tests;
