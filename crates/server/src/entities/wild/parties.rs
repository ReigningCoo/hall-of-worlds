//! Which players share a live area: those near enough that what one of them
//! has round them, another has too. A crowd too wide for one area is cut
//! where its players stand furthest apart, so that each still has the blocks
//! round them in their own (`share.rs`).

use shared::wilderness::BlockPos;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::AREA_BLOCKS;
use super::core::Core;

/// Players this many blocks apart or nearer share an area: any further, and
/// the blocks round them don't overlap.
const JOIN_BLOCKS: i64 = 2 * AREA_BLOCKS;

/// Players already sharing one go on until they are further than this, so
/// walking to and fro over a line doesn't part them each time.
const STAY_BLOCKS: i64 = JOIN_BLOCKS + 1;

/// The most blocks across the players coming together in an area may be.
const JOIN_ACROSS: i64 = STAY_BLOCKS;

/// The most blocks across the players of one area may be, which bounds its
/// level's size: one more than for coming together, so that a crowd at the
/// limit isn't cut and joined with every step.
const MOST_ACROSS: i64 = JOIN_ACROSS + 1;

/// Players this many blocks apart have none of the blocks beside them in
/// common, so a crowd cut between them leaves both all of theirs.
const CLEAR_BLOCKS: i64 = 3;

/// A player in the wilderness.
#[derive(Clone, Copy, Debug)]
pub(super) struct Walker {
    /// The area they are in (0 for none yet).
    pub(super) area: u32,
    pub(super) block: BlockPos,
    /// Their cell, in their own frame round the planet.
    pub(super) at: (i64, i64),
}

impl Walker {
    /// Whether these two are to share an area, if the crowd they are in isn't
    /// too wide for one.
    fn near(&self, other: &Self) -> bool {
        let together = self.area != 0 && self.area == other.area;
        let reach = if together { STAY_BLOCKS } else { JOIN_BLOCKS };
        Core::at(self.block).apart(Core::at(other.block)) <= reach
    }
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

/// `walkers` put together. Where an area's players part, the most of them
/// come first, to be given it.
pub(super) fn parties(walkers: &[Walker]) -> Vec<Party> {
    let mut found = Vec::new();
    settle(walkers, (0..walkers.len()).collect(), &mut found);
    found.sort_by_key(|party| {
        let first = party.areas.first().copied().unwrap_or(u32::MAX);
        (first, Reverse(party.members.len()), party.members[0])
    });
    found
}

/// Puts `members` into parties: those linked by standing near each other,
/// cut for as long as they are too wide.
fn settle(walkers: &[Walker], members: Vec<usize>, found: &mut Vec<Party>) {
    for group in linked(walkers, members) {
        match cut(walkers, &group) {
            Some((one, other)) => {
                settle(walkers, one, found);
                settle(walkers, other, found);
            }
            None => found.push(Party {
                core: core_of(walkers, &group),
                areas: areas_of(walkers, &group),
                members: group,
            }),
        }
    }
}

/// `members` in groups, each near another of its own and nobody of another's.
fn linked(walkers: &[Walker], members: Vec<usize>) -> Vec<Vec<usize>> {
    let mut left = members;
    let mut groups = Vec::new();
    while !left.is_empty() {
        let mut group = vec![left.remove(0)];
        let mut next = 0;
        while let Some(&n) = group.get(next) {
            let (near, far) = (left.into_iter()).partition(|&m| walkers[n].near(&walkers[m]));
            let near: Vec<usize> = near;
            group.extend(near);
            left = far;
            next += 1;
        }
        group.sort_unstable();
        groups.push(group);
    }
    groups
}

/// A group in two.
type Sides = (Vec<usize>, Vec<usize>);

/// The two sides of a group too wide for one area, cut between its rows or
/// columns of blocks: where those either side keep all the blocks beside them
/// if there is such a gap, then where its areas part already, then at the
/// widest. `None` if one area does for it.
fn cut(walkers: &[Walker], group: &[usize]) -> Option<Sides> {
    let most = most_across(walkers, group);
    let along: [fn(BlockPos) -> i64; 2] = [|block| block.x, |block| block.y];
    let mut best: Option<((i64, bool, i64), Sides)> = None;
    for place in along {
        let at = |n: usize| place(walkers[n].block);
        let lines: Vec<i64> = (group.iter().map(|&n| at(n)))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if lines[lines.len() - 1] - lines[0] < most {
            continue;
        }
        for pair in lines.windows(2) {
            let gap = pair[1] - pair[0];
            let sides: Sides = group.iter().partition(|&&n| at(n) <= pair[0]);
            let parted = areas_of(walkers, &sides.0).is_disjoint(&areas_of(walkers, &sides.1));
            let how_good = (gap.min(CLEAR_BLOCKS), parted, gap);
            if best.as_ref().is_none_or(|(least, _)| how_good > *least) {
                best = Some((how_good, sides));
            }
        }
    }
    best.map(|(_, sides)| sides)
}

/// How many blocks across this group may be: as wide as those of it sharing an
/// area stand now, up to `MOST_ACROSS`, or `JOIN_ACROSS` if that is more.
fn most_across(walkers: &[Walker], group: &[usize]) -> i64 {
    let mut sharing: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for &n in group.iter().filter(|&&n| walkers[n].area != 0) {
        sharing.entry(walkers[n].area).or_default().push(n);
    }
    let widest = (sharing.values())
        .map(|members| core_of(walkers, members).across())
        .max();
    widest.unwrap_or(0).clamp(JOIN_ACROSS, MOST_ACROSS)
}

/// The smallest core holding these, who are never none.
fn core_of(walkers: &[Walker], members: &[usize]) -> Core {
    let first = Core::at(walkers[members[0]].block);
    (members.iter()).fold(first, |core, &n| core.with(Core::at(walkers[n].block)))
}

/// The areas these are in.
fn areas_of(walkers: &[Walker], members: &[usize]) -> BTreeSet<u32> {
    let areas = members.iter().map(|&n| walkers[n].area);
    areas.filter(|&area| area != 0).collect()
}

#[cfg(test)]
mod tests;
