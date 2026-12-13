//! Links making traps into sequences: when a trap or trigger goes off, it
//! sets off the next ones in order, a step at a time, like a spell's steps.
//! Limits are Claude's first guesses (plan, for the owner to check in play).

use serde::{Deserialize, Serialize};

use crate::id::Id;

/// How far a link reaches, in cells (the larger of the two distances).
pub const LINK_CELLS: u32 = 5;
/// The most traps one trap or trigger sets off next.
pub const MOST_NEXT: usize = 4;
/// The most traps in one sequence, the first included.
pub const MOST_IN_SEQUENCE: usize = 8;
/// The time between one step of a sequence and the next, in milliseconds.
pub const STEP_MS: u32 = 500;

/// The traps a set trap sets off next, in order. Hidden like a trap.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Links {
    pub next: Vec<Id>,
}

/// Why a link can't be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkRefused {
    /// Further than `LINK_CELLS`.
    TooFar,
    /// Already setting off `MOST_NEXT`.
    TooMany,
    /// To itself, or to one already in its sequence.
    Loop,
    /// The sequence would be longer than `MOST_IN_SEQUENCE`.
    TooLong,
}

impl Links {
    /// Whether a link from a trap at `from` to one at `to` (cells) may be
    /// added, given the sequence the first starts (`sequence`) and how many
    /// traps the second's own sequence holds (1 alone).
    pub fn may_add(
        &self,
        from: (i32, i32),
        to: (i32, i32),
        to_id: Id,
        sequence_now: &[Vec<Id>],
        to_sequence_len: usize,
    ) -> Result<(), LinkRefused> {
        let far = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1));
        if far > LINK_CELLS {
            return Err(LinkRefused::TooFar);
        }
        if self.next.len() >= MOST_NEXT {
            return Err(LinkRefused::TooMany);
        }
        if sequence_now.iter().flatten().any(|&id| id == to_id) {
            return Err(LinkRefused::Loop);
        }
        let len: usize = sequence_now.iter().map(Vec::len).sum();
        if len + to_sequence_len > MOST_IN_SEQUENCE {
            return Err(LinkRefused::TooLong);
        }
        Ok(())
    }
}

/// The sequence `start` begins, as steps: the first step is `start` alone,
/// each next step the traps the step before links to, in order, each trap
/// once only and no more than `MOST_IN_SEQUENCE` in all. `next_of` gives a
/// trap's links (none for one that is gone).
pub fn sequence<'a>(start: Id, next_of: impl Fn(Id) -> Option<&'a Links>) -> Vec<Vec<Id>> {
    let mut steps = vec![vec![start]];
    let mut seen = vec![start];
    loop {
        let mut step = Vec::new();
        for &id in steps.last().expect("a first step") {
            for &next in next_of(id).map_or(&[][..], |links| &links.next) {
                if seen.len() < MOST_IN_SEQUENCE && !seen.contains(&next) {
                    seen.push(next);
                    step.push(next);
                }
            }
        }
        if step.is_empty() {
            return steps;
        }
        steps.push(step);
    }
}
