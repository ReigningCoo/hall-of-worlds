//! Which traps of a site become puzzles (trap puzzles plan PR 2): the kinds
//! of site that get them, the share by depth, which traps may be, and the
//! shares rolled for each puzzle. All first guesses.

use super::super::TrapSite;
use crate::poi::PoiKind;
use crate::trap::{Mount, SafetyKind, SetTrap, Setter, TrapPiece, Trigger};

/// The first floor (counted from the one entered by) puzzles go on.
pub const PUZZLE_FROM_DEPTH: u32 = 2;
/// Out of 100: how many complicated traps there are puzzles, rising each
/// floor deeper to at most `PUZZLE_MOST_PERCENT`; kobolds' floors more.
pub const PUZZLE_PERCENT: u64 = 25;
pub const PUZZLE_PERCENT_PER_FLOOR: u64 = 10;
pub const PUZZLE_MOST_PERCENT: u64 = 60;
pub const KOBOLD_PUZZLE_PERCENT: u64 = 10;
/// Out of 100: puzzles of three parts (the rest two).
pub const THREE_PARTS_PERCENT: u64 = 40;
/// Out of 100: puzzles starting with one part already right.
pub const ONE_RIGHT_PERCENT: u64 = 5;
/// Out of 100: puzzles where a wrong flip sets the trap off.
pub const TRAPPED_PERCENT: u64 = 10;
/// Out of 100: the most parts reached only past a trap Levitate passes over.
pub const LEVITATE_PART_PERCENT: u64 = 5;

/// Whether a kind of site gets puzzles: built and dug places, never natural
/// caves.
pub fn has_puzzles(site: TrapSite) -> bool {
    use PoiKind::*;
    matches!(
        site,
        TrapSite::Poi(
            Ruins
                | Crypt
                | MossyCrypt
                | BloodyCrypt
                | Mausoleum
                | Grave
                | StonePyramid
                | SandPyramid
                | Castle
                | Fort
                | StoneTower
                | WoodenTower
        )
    )
}

/// Out of 100: how many complicated traps are puzzles on a floor `depth`
/// floors from the one entered by.
pub fn puzzle_percent(depth: u32, makers: bool) -> u64 {
    if depth < PUZZLE_FROM_DEPTH {
        return 0;
    }
    let deeper = u64::from(depth - PUZZLE_FROM_DEPTH) * PUZZLE_PERCENT_PER_FLOOR;
    let percent = (PUZZLE_PERCENT + deeper).min(PUZZLE_MOST_PERCENT);
    percent + if makers { KOBOLD_PUZZLE_PERCENT } else { 0 }
}

/// Whether a placed trap could become a puzzle: the site's own, a
/// complicated device on the ground or a wall, without a lock (its key is
/// already given out).
pub(super) fn may_be_puzzle(trap: &SetTrap) -> bool {
    let TrapPiece::Device(device) = trap.piece else {
        return false;
    };
    trap.setter == Setter::Site
        && !trap.spent
        && super::super::safeties::takes_safety(device)
        && matches!(trap.at.mount(), Mount::Ground | Mount::Wall)
        && !matches!(trap.safety.map(|s| s.kind), Some(SafetyKind::Lock(_)))
}

/// Whether Levitate passes over it without setting it off.
pub(super) fn levitated_over(trap: &SetTrap) -> bool {
    matches!(trap.piece, TrapPiece::Device(d) if d.trigger(trap.at.mount()) == Trigger::Step)
}
