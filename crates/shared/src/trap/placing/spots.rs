//! Where generated traps go: walkable cells anyone can reach, away from the
//! ways in, never in a doorway, on furniture, in water or under a mob,
//! corridors (a cell with walls either side) three times as likely, two
//! cells apart at least; and the walls beside or near a trap.

use super::{Denizen, TrapGround};
use crate::dungeon::{Cell, Level};

/// How far from stairs and the way in a trap must be (larger distance).
const FROM_STARTS: i64 = 3;
/// How far a safety on a wall may be from its trap.
pub(super) const SAFETY_REACH: i64 = 3;

const SIDES: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

fn far(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// Whether a trap could go on the ground at `at`.
pub(super) fn fits(ground: &TrapGround, denizens: &[Denizen], at: (i64, i64)) -> bool {
    let level = ground.level;
    let (x, y) = at;
    level.contains(x, y)
        && level.is_walkable(x, y)
        && !level.is_opening(x, y)
        && !level.cell(x, y).is_liquid()
        && level.furniture_at(x, y).is_none()
        && ground.reach.contains(&at)
        && ground.starts.iter().all(|&s| far(s, at) >= FROM_STARTS)
        && denizens.iter().all(|d| d.at != at)
}

/// A corridor: open on two opposite sides and walled on the other two.
fn is_corridor(level: &Level, (x, y): (i64, i64)) -> bool {
    let wall = |dx: i64, dy: i64| level.is_wall(x + dx, y + dy);
    (wall(0, -1) && wall(0, 1) && !wall(-1, 0) && !wall(1, 0))
        || (wall(-1, 0) && wall(1, 0) && !wall(0, -1) && !wall(0, 1))
}

/// `count` cells for traps, by each cell's roll (a corridor's a third),
/// lowest first, none within a cell of another.
pub(super) fn chosen(
    ground: &TrapGround,
    denizens: &[Denizen],
    count: usize,
    roll: &impl Fn(&[i64]) -> u64,
) -> Vec<(i64, i64)> {
    let (min_x, min_y, width, height) = ground.level.bounds();
    let mut scored: Vec<(u64, (i64, i64))> = (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&at| fits(ground, denizens, at))
        .map(|at| {
            let score = roll(&[at.0, at.1, 0]) % 3_000;
            let corridor = is_corridor(ground.level, at);
            (if corridor { score / 3 } else { score }, at)
        })
        .collect();
    scored.sort_unstable();
    let mut taken: Vec<(i64, i64)> = Vec::new();
    for (_, at) in scored {
        if taken.len() >= count {
            break;
        }
        if taken.iter().all(|&t| far(t, at) >= 2) {
            taken.push(at);
        }
    }
    taken
}

/// A wall cell beside `at` (a side by `roll`), for an arrow trap to shoot
/// from.
pub(super) fn wall_beside(level: &Level, (x, y): (i64, i64), roll: u64) -> Option<(i64, i64)> {
    let first = (roll % 4) as usize;
    (0..4)
        .map(|n| SIDES[(first + n) % 4])
        .map(|(dx, dy)| (x + dx, y + dy))
        .find(|&(wx, wy)| level.is_wall(wx, wy) && level.cell(wx, wy) != Cell::SecretDoor)
}

/// A wall cell within `SAFETY_REACH` of `at` that someone can stand beside
/// without standing on `at` (a lever, hole or heat catch on it), by `roll`.
pub(super) fn wall_near(ground: &TrapGround, at: (i64, i64), roll: u64) -> Option<(i64, i64)> {
    let level = ground.level;
    let reach = SAFETY_REACH;
    let mut walls: Vec<(i64, i64)> = (-reach..=reach)
        .flat_map(|dy| (-reach..=reach).map(move |dx| (at.0 + dx, at.1 + dy)))
        .filter(|&(x, y)| level.contains(x, y) && level.is_wall(x, y))
        // Never a secret door, which is a wall while shut.
        .filter(|&(x, y)| level.cell(x, y) != Cell::SecretDoor)
        .filter(|&(x, y)| {
            SIDES.iter().any(|&(dx, dy)| {
                let stand = (x + dx, y + dy);
                stand != at && ground.reach.contains(&stand) && level.is_walkable(stand.0, stand.1)
            })
        })
        .collect();
    if walls.is_empty() {
        return None;
    }
    walls.sort_unstable();
    Some(walls[(roll % walls.len() as u64) as usize])
}
