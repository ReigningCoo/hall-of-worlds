//! Where a puzzle's parts go: cells reached from the way in without passing
//! its own trap (or any later puzzle's), another floor preferred when one is
//! reached, else away from the trap on its own floor. A lever or wheel goes
//! in a wall beside its cell, a floor stone in the floor.

use std::collections::{BTreeMap, BTreeSet};

use super::PuzzleFloor;
use super::walk::FloorCell;
use crate::dungeon::{Cell, Level};
use crate::trap::{PartAt, PartKind};

/// Out of 100: how often a part goes on another floor when one is reached.
pub(super) const OTHER_FLOOR_PERCENT: u64 = 65;
/// On the trap's own floor, how far from it (larger distance) a part is
/// kept when it can be.
pub(super) const AWAY_FROM_TRAP: i64 = 6;
/// The nearest a part may be to its trap, another trap, stairs, the way in
/// or another part (larger distance).
const APART: i64 = 2;

const SIDES: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

fn far(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// Cells kept clear of parts: every trap's cell, stairs, the way in, and
/// parts already placed, each floor by its place in the list.
pub(super) type Kept = BTreeMap<usize, Vec<(i64, i64)>>;

/// Walls with a part set in them already.
pub(super) type Walls = BTreeSet<FloorCell>;

/// Whether a part could stand at `cell` of `floor`.
fn fits(level: &Level, kept: &[(i64, i64)], (x, y): (i64, i64)) -> bool {
    level.is_walkable(x, y)
        && !level.is_opening(x, y)
        && !level.cell(x, y).is_liquid()
        && level.furniture_at(x, y).is_none()
        && kept.iter().all(|&k| far(k, (x, y)) >= APART)
}

/// A wall beside `cell` a lever or wheel can be set in (never a secret
/// door, nor one with a part in it, perhaps from its other side), the first
/// from a side by `roll`.
fn wall_by(
    level: &Level,
    (x, y): (i64, i64),
    roll: u64,
    taken: impl Fn((i64, i64)) -> bool,
) -> Option<(i64, i64)> {
    let first = (roll % 4) as usize;
    (0..4)
        .map(|n| SIDES[(first + n) % 4])
        .map(|(dx, dy)| (x + dx, y + dy))
        .filter(|&(wx, wy)| level.is_wall(wx, wy) && level.cell(wx, wy) != Cell::SecretDoor)
        .find(|&at| !taken(at))
}

/// The cells a part of the trap at `trap` may go on, from `reached`, in
/// order: another floor's if the roll says so and there are any, else its
/// own floor's away from it if any, else its own floor's.
pub(super) fn spots(
    floors: &[PuzzleFloor],
    reached: &[FloorCell],
    kept: &Kept,
    trap: FloorCell,
    roll: u64,
) -> Vec<FloorCell> {
    let none = Vec::new();
    let fit: Vec<FloorCell> = (reached.iter().copied())
        .filter(|&(slot, at)| fits(floors[slot].level, kept.get(&slot).unwrap_or(&none), at))
        .collect();
    let (other, own): (Vec<FloorCell>, Vec<FloorCell>) =
        fit.into_iter().partition(|&(slot, _)| slot != trap.0);
    if !other.is_empty() && (own.is_empty() || roll % 100 < OTHER_FLOOR_PERCENT) {
        return other;
    }
    let away: Vec<FloorCell> = (own.iter().copied())
        .filter(|&(_, at)| far(at, trap.1) >= AWAY_FROM_TRAP)
        .collect();
    if away.is_empty() { own } else { away }
}

/// The part at `(slot, cell)`: a lever, wheel or floor stone by `roll`, a
/// floor stone where no wall is beside it but those in `walls`.
pub(super) fn part_at(
    floors: &[PuzzleFloor],
    (slot, cell): FloorCell,
    roll: u64,
    walls: &Walls,
) -> (PartKind, PartAt) {
    let floor = &floors[slot];
    let wall = wall_by(floor.level, cell, roll / 100, |at| {
        walls.contains(&(slot, at))
    });
    let kind = match (wall, roll % 100) {
        (Some(_), 0..45) => PartKind::Lever,
        (Some(_), 45..70) => PartKind::Wheel,
        _ => PartKind::FloorStone,
    };
    let to_i32 = |(x, y): (i64, i64)| (x as i32, y as i32);
    let wall = wall.filter(|_| kind != PartKind::FloorStone);
    let at = PartAt {
        level: floor.index,
        cell: to_i32(cell),
        wall: wall.map(to_i32),
    };
    (kind, at)
}
