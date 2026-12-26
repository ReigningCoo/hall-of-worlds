//! The one rule for a move on a level: a creature's circle going straight from
//! one spot to another.

use super::gaps::{gaps, goes_back_in};
use super::out_of_depth::flounders_over;
use super::{Blocker, Footing, blockers_near, has_footing_by, squeeze_per_mille};
use crate::creature::Size;
use crate::dungeon::Level;
use crate::spot::Spot;

/// The longest jump, in units: two cells diagonally (as far as a jump went
/// on whole cells).
pub const JUMP_REACH: u64 = 679;

/// How a legal move goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Passage {
    /// How much slower than walking freely, in thousandths (`squeeze`).
    pub squeeze_per_mille: u32,
    /// The cell jumped over (liquid, a hole or a fence), if it is a jump.
    pub jumped: Option<(i64, i64)>,
    /// They started out of their depth, over deep water or a hole with no
    /// footing there, and get along slowly (`FLOUNDER_PER_MILLE`).
    pub flounders: bool,
}

/// Whether a creature of `size` may move straight from `from` to `to`, and how
/// (`None`: it may not). The end needs footing (`has_footing`); the middle's
/// line may cross no cell without footing unless the move is a jump: no longer
/// than `JUMP_REACH`, over one cell of liquid, holes or fence and nothing else.
/// The circle, swept along, must keep at least half its radius from every
/// blocker but the fence it jumps (squeezing where it has less than its
/// radius). Someone already out of their depth, over deep water or a hole,
/// may go on over more of the same, however far, and out of it: slowly, never
/// as a jump (`Passage::flounders`), and never over ground and in again, which
/// nobody may do from that ground.
pub fn check_segment(level: &Level, size: Size, from: Spot, to: Spot) -> Option<Passage> {
    check_segment_by(level, size, Footing::Walks, from, to)
}

/// `check_segment` for someone who may swim deep water or float: for a
/// swimmer, water is footing (`has_footing_by`), swum rather than jumped; for
/// someone floating, holes and water; for someone seeping (a slime), closed
/// doors, passed under; for someone flying, liquid, holes and fences, flown
/// over (never jumped: a fence's bar doesn't stop them); for a fish
/// (`Footing::Aquatic`), water only, never jumped out of or over anything.
pub fn check_segment_by(
    level: &Level,
    size: Size,
    footing: Footing,
    from: Spot,
    to: Spot,
) -> Option<Passage> {
    let seeps = footing == Footing::Seeps;
    let flies = footing == Footing::Flies;
    let aquatic = footing == Footing::Aquatic;
    let footing = |x, y| has_footing_by(level, footing, x, y);
    let (tx, ty) = to.cell();
    let start = from.cell();
    let over = |cell| flounders_over(level, start, cell);
    // Left over water or a hole when a Levitate ends or ice thaws. Nobody has
    // room to stand there, though: a move nowhere is still refused.
    let out_of_depth = from != to && !footing(start.0, start.1) && over(start);
    if !footing(tx, ty) && !(out_of_depth && over((tx, ty))) {
        return None;
    }
    let most = if out_of_depth { usize::MAX } else { 1 };
    let gaps = gaps(level, &footing, (from, to), most)?;
    let flounders = out_of_depth && gaps.iter().all(|&cell| over(cell));
    let mut jumped = None;
    if !flounders {
        if gaps.len() > 1 || gaps.iter().any(|&(x, y)| !level.cell(x, y).is_jumpable()) {
            return None;
        }
        jumped = gaps.first().copied();
    } else if goes_back_in(&footing, (from, to), &gaps) {
        return None;
    }
    let low = Spot::new(from.x.min(to.x), from.y.min(to.y));
    let high = Spot::new(from.x.max(to.x), from.y.max(to.y));
    let radius = size.radius();
    let mut clearance = radius;
    let blockers: Vec<Blocker> = blockers_near(level, low, high, radius);
    // Crossing a fence is jumping it (flying over it, for a flyer).
    for blocker in &blockers {
        if let Some(cell) = blocker.fence
            && !flies
            && !flounders
            && blocker.shape.clearance(from, to) == 0
        {
            if jumped.is_some_and(|j| j != cell) {
                return None;
            }
            jumped = Some(cell);
        }
    }
    for blocker in &blockers {
        if blocker.fence.is_some() && (flies || blocker.fence == jumped) {
            continue;
        }
        // Under a closed door.
        if blocker.door && seeps {
            continue;
        }
        clearance = clearance.min(blocker.shape.clearance(from, to));
    }
    if jumped.is_some() && (aquatic || from.distance(to) > JUMP_REACH) {
        return None;
    }
    Some(Passage {
        squeeze_per_mille: squeeze_per_mille(radius, clearance)?,
        jumped,
        flounders,
    })
}

/// `check_segment` as a yes or no.
pub fn segment_is_legal(level: &Level, size: Size, from: Spot, to: Spot) -> bool {
    check_segment(level, size, from, to).is_some()
}

/// What a move takes, in units of distance walked freely: its length, longer
/// by any squeeze. `None` if it isn't legal.
pub fn segment_cost(level: &Level, size: Size, from: Spot, to: Spot) -> Option<u64> {
    let passage = check_segment(level, size, from, to)?;
    Some(from.distance(to) * passage.squeeze_per_mille as u64 / 1000)
}
