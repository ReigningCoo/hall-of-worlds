//! Which players share a live area: those near enough that what one of them
//! has round them, another has too.

use shared::wilderness::BlockPos;
use std::collections::BTreeSet;

use super::AREA_BLOCKS;
use super::core::Core;

/// Players this many blocks apart or nearer share an area: any further, and
/// the blocks round them don't overlap.
const JOIN_BLOCKS: i64 = 2 * AREA_BLOCKS;

/// Players already sharing one go on until they are further than this, so
/// walking to and fro over a line doesn't part them each time.
const STAY_BLOCKS: i64 = JOIN_BLOCKS + 1;

/// The most blocks across the players of one area may be, which bounds its
/// level's size. A crowd spread wider is in more than one area.
const MOST_ACROSS: i64 = STAY_BLOCKS + 1;

/// A player in the wilderness.
#[derive(Clone, Copy, Debug)]
pub(super) struct Walker {
    /// The area they are in (0 for none yet).
    pub(super) area: u32,
    pub(super) block: BlockPos,
    /// Their cell, in their own frame round the planet.
    pub(super) at: (i64, i64),
}

/// Players who are to share an area.
#[derive(Clone, Debug)]
pub(super) struct Party {
    pub(super) core: Core,
    /// The areas they have been in until now.
    pub(super) areas: BTreeSet<u32>,
    /// Which of the walkers they are.
    pub(super) members: Vec<usize>,
}

impl Party {
    /// Whether these are to share one.
    fn takes(&self, other: &Self) -> bool {
        let together = !self.areas.is_disjoint(&other.areas);
        let reach = if together { STAY_BLOCKS } else { JOIN_BLOCKS };
        self.core.apart(other.core) <= reach && self.core.with(other.core).across() <= MOST_ACROSS
    }

    fn join(&mut self, other: Self) {
        self.core = self.core.with(other.core);
        self.areas.extend(other.areas);
        self.members.extend(other.members);
    }
}

/// `walkers` put together: those who share an area already first.
pub(super) fn parties(walkers: &[Walker]) -> Vec<Party> {
    let mut order: Vec<usize> = (0..walkers.len()).collect();
    order.sort_by_key(|&n| walkers[n].area);
    let mut parties: Vec<Party> = Vec::new();
    for n in order {
        let alone = Party {
            core: Core::at(walkers[n].block),
            areas: (walkers[n].area != 0)
                .then_some(walkers[n].area)
                .into_iter()
                .collect(),
            members: vec![n],
        };
        match parties.iter_mut().find(|party| party.takes(&alone)) {
            Some(party) => party.join(alone),
            None => parties.push(alone),
        }
    }
    // One who joined late may have brought two together.
    while let Some((a, b)) = two_to_join(&parties) {
        let other = parties.remove(b);
        parties[a].join(other);
    }
    parties
}

/// Two parties that are to share an area, the earlier first.
fn two_to_join(parties: &[Party]) -> Option<(usize, usize)> {
    (0..parties.len()).find_map(|a| {
        let b = (a + 1..parties.len()).find(|&b| parties[a].takes(&parties[b]))?;
        Some((a, b))
    })
}

#[cfg(test)]
mod tests;
