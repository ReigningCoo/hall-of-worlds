//! A sequence firing step by step (traps plan PR 2): when a trap or trigger
//! goes off, the traps it links to go off `STEP_MS` later, theirs a step
//! after that, like a spell's steps. A trap that is gone (disarmed), spent
//! or safe neither goes off nor sets off its own links: the sequence stops
//! there.

use super::{Links, sequence};
use crate::id::Id;

/// One trap of a sequence going off, `after_ms` after the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Firing {
    pub trap: Id,
    pub after_ms: u32,
}

/// What goes off when `start` does, in order, the first itself at 0.
/// `next_of` gives a trap's links (`None` for one that is gone); `ready`
/// whether a trap can go off now (`SetTrap::is_ready_now`). `start` is
/// taken to be going off.
pub fn firing<'a>(
    start: Id,
    next_of: impl Fn(Id) -> Option<&'a Links>,
    ready: impl Fn(Id) -> bool,
) -> Vec<Firing> {
    let carries = |id: Id| id == start || ready(id);
    let steps = sequence(start, |id| next_of(id).filter(|_| carries(id)));
    let mut fired = Vec::new();
    for (step, ids) in (0u32..).zip(steps) {
        for trap in ids.into_iter().filter(|&id| carries(id)) {
            fired.push(Firing {
                trap,
                after_ms: step * super::STEP_MS,
            });
        }
    }
    fired
}
