//! The blocks a live area is round (`Core`): the smallest rectangle holding
//! the blocks its players were in when it was last centred.

use shared::wilderness::BlockPos;
use std::collections::BTreeSet;

use super::{AREA_BLOCKS, INNER_BLOCKS};

/// A rectangle of blocks, both corners in it. Counted plainly, not round the
/// planet: players either side of its seam are in areas of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Core {
    pub(super) min: BlockPos,
    pub(super) max: BlockPos,
}

impl Core {
    /// Round one player.
    pub(super) fn at(block: BlockPos) -> Self {
        Self {
            min: block,
            max: block,
        }
    }

    /// The smallest holding both.
    pub(super) fn with(self, other: Self) -> Self {
        Self {
            min: BlockPos {
                x: self.min.x.min(other.min.x),
                y: self.min.y.min(other.min.y),
            },
            max: BlockPos {
                x: self.max.x.max(other.max.x),
                y: self.max.y.max(other.max.y),
            },
        }
    }

    /// How many blocks across it is, the longer way.
    pub(super) fn across(self) -> i64 {
        (self.max.x - self.min.x).max(self.max.y - self.min.y) + 1
    }

    /// How many blocks lie from one to the other: 0 if they overlap, 1 if
    /// they are side by side.
    pub(super) fn apart(self, other: Self) -> i64 {
        let x = (other.min.x - self.max.x).max(self.min.x - other.max.x);
        let y = (other.min.y - self.max.y).max(self.min.y - other.max.y);
        x.max(y).max(0)
    }

    /// Whether an area centred on this still does for players now in `now`:
    /// none of its sides is more than `INNER_BLOCKS` off, so nobody sees past
    /// its edge, and it holds little more than they need.
    pub(super) fn does_for(self, now: Self) -> bool {
        [
            self.min.x - now.min.x,
            self.min.y - now.min.y,
            self.max.x - now.max.x,
            self.max.y - now.max.y,
        ]
        .into_iter()
        .all(|off| off.abs() <= INNER_BLOCKS)
    }

    /// The blocks an area centred on it holds, if nobody else does:
    /// `AREA_BLOCKS` more each side, on a planet `columns` blocks round.
    pub(super) fn blocks(self, columns: i64) -> BTreeSet<BlockPos> {
        let rows = self.min.y - AREA_BLOCKS..=self.max.y + AREA_BLOCKS;
        rows.flat_map(|y| {
            (self.min.x - AREA_BLOCKS..=self.max.x + AREA_BLOCKS).map(move |x| BlockPos {
                x: x.rem_euclid(columns),
                y,
            })
        })
        .collect()
    }
}
