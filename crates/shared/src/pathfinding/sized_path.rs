//! Routes for creatures of a size between any two spots: A* over cells'
//! middles with room for them (`clearance::RoomMap`), each move checked by the
//! one rule (`clearance::check_segment_by`: a good swimmer swims water) and
//! priced as moves are (`movement::LevelWay`: slopes, wading, jumps) with its
//! squeeze, then straightened to any angle (`straighten_spots`). Others in
//! the way (`find_sized_path_among`) are gone round where there is a
//! reasonable way, squeezed past where there isn't.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::DIRECTIONS;
use super::straighten_spots::straighten_among;
use super::way_ashore::way_ashore;
use crate::clearance::{
    Footing, Other, RoomMap, check_segment_by, crowd_per_mille, has_footing_by, passes_through,
};
use crate::dungeon::{Cell, Level};
use crate::movement::{LevelWay, PIECE};
use crate::spot::{CELL_SPAN, FINE, Spot};

/// A route of straight moves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SizedPath {
    /// The spots it goes through, starting where it starts.
    pub spots: Vec<Spot>,
    /// What it takes, in units of walking on flat open ground
    /// (`LevelWay::cost`), longer by squeezes.
    pub cost: u64,
    /// Whether it ends at the goal; if not, it ends at the middle of the cell
    /// nearest the goal that could be reached.
    pub reached: bool,
}

/// What going through (squeezing past) someone adds to a move, on top of the
/// squeeze itself: three cells' flat walk, so a route goes round people when
/// that is no more than about three cells longer, and through them otherwise.
pub const PAST_SOMEONE: u64 = 3 * CELL_SPAN as u64;

/// What a straight move from `a` to `b` takes along `way` for `rooms`'s size,
/// squeezes and all, in `spot::FINE` parts of a unit (as `LevelWay::fine_cost`,
/// so a route of short legs comes out no cheaper than one long one), if it can
/// be taken (a jump only if `jumps`): past `others` (never enemies: they are
/// left out by `allowed`), slower by the squeeze and `PAST_SOMEONE` dearer.
pub(super) fn move_cost(
    way: &LevelWay,
    rooms: &RoomMap,
    others: &[Other],
    (a, b): (Spot, Spot),
    jumps: bool,
) -> Option<u64> {
    let passage = check_segment_by(way.level, rooms.size(), rooms.footing(), a, b)?;
    let jumped = passage.jumped.is_some();
    if jumped && !jumps {
        return None;
    }
    let crowd = crowd_per_mille(rooms.size(), a, b, others)?;
    let squeeze = u64::from(passage.squeeze_per_mille.max(crowd));
    let past = match passes_through(rooms.size(), a, b, others) {
        true => PAST_SOMEONE * FINE,
        false => 0,
    };
    Some(way.fine_cost(a, b, jumped) * squeeze / 1000 + past)
}

/// The quickest route along `way` (its level, ground and gait) for creatures
/// of `rooms`'s size (a swimmer's, if it was made for one) from `from` to
/// `to`, through cells `allowed` accepts, no dearer than `max_cost` (which
/// keeps a search cheap), straightened to any angle. Slopes and wading count,
/// terrain doesn't (`way.terrain` is left out of the search). As `find_path`,
/// if the goal can't be reached it goes to the reachable cell nearest it:
/// check `reached`.
pub fn find_sized_path(
    way: &LevelWay,
    rooms: &RoomMap,
    from: Spot,
    to: Spot,
    max_cost: Option<u64>,
    allowed: impl Fn(i64, i64) -> bool,
) -> SizedPath {
    find_sized_path_among(way, rooms, (from, to), &[], max_cost, allowed)
}

/// `find_sized_path` with `others` in the way (creatures that aren't
/// enemies: leave enemies' cells out by `allowed`): each move through one is
/// slower by the squeeze and `PAST_SOMEONE` dearer, so the route goes round
/// them where it reasonably can and squeezes past where it can't. `cost`
/// counts both.
pub fn find_sized_path_among(
    way: &LevelWay,
    rooms: &RoomMap,
    (from, to): (Spot, Spot),
    others: &[Other],
    max_cost: Option<u64>,
    allowed: impl Fn(i64, i64) -> bool,
) -> SizedPath {
    let way = LevelWay {
        terrain: None,
        ..*way
    };
    let level = way.level;
    let (start, goal) = (from.cell(), to.cell());
    let seeds = starts(&way, rooms, others, from, &allowed);
    if seeds.is_empty() {
        return SizedPath::default();
    }
    let (min_x, min_y, width, height) = level.bounds();
    let index = |(x, y): (i64, i64)| ((y - min_y) * width + (x - min_x)) as usize;
    let distance = |at: (i64, i64)| Spot::middle_of(at).distance(Spot::middle_of(goal));
    // Never more than the real cost: a good swimmer or jumper goes quicker
    // than walking, slopes only add, and a unit a piece covers any rounding.
    // In `FINE` parts, as `move_cost`.
    let cheapest = u64::from(way.gait.cheapest_per_mille());
    let least = |at| {
        let d = distance(at);
        (d * cheapest / 1000).saturating_sub(d / PIECE + 1) * FINE
    };
    let max_cost = max_cost.map(|max| max.saturating_mul(FINE));

    let mut best = vec![u64::MAX; (width * height) as usize];
    // A cell the route starts from comes from itself.
    let mut came_from = vec![start; best.len()];
    let mut open = BinaryHeap::new();
    let mut nearest = (u64::MAX, start);
    for (cell, cost) in seeds {
        best[index(cell)] = cost;
        came_from[index(cell)] = cell;
        open.push(Reverse((cost + least(cell), distance(cell), cost, cell)));
        nearest = nearest.min((distance(cell), cell));
    }

    while let Some(Reverse((_, left, cost, at))) = open.pop() {
        if cost > best[index(at)] {
            continue;
        }
        nearest = nearest.min((left, at));
        if at == goal {
            break;
        }
        for (dx, dy) in DIRECTIONS {
            for reach in [1, 2] {
                let next = (at.0 + dx * reach, at.1 + dy * reach);
                let jumps = reach == 2;
                if jumps && !jumpable(level, rooms.footing(), (at.0 + dx, at.1 + dy)) {
                    continue;
                }
                if !rooms.has_room(next.0, next.1) || !allowed(next.0, next.1) {
                    continue;
                }
                let between = (Spot::middle_of(at), Spot::middle_of(next));
                let Some(step) = move_cost(&way, rooms, others, between, jumps) else {
                    continue;
                };
                let next_cost = cost + step;
                if next_cost >= best[index(next)] || max_cost.is_some_and(|max| next_cost > max) {
                    continue;
                }
                best[index(next)] = next_cost;
                came_from[index(next)] = at;
                open.push(Reverse((
                    next_cost + least(next),
                    distance(next),
                    next_cost,
                    next,
                )));
            }
        }
    }

    let end = nearest.1;
    let mut cells = vec![end];
    let mut at = end;
    while came_from[index(at)] != at {
        at = came_from[index(at)];
        cells.push(at);
    }
    cells.reverse();
    let mut spots = vec![from];
    spots.extend(cells.into_iter().map(Spot::middle_of));
    let last = *spots.last().expect("there is a start");
    let reached = end == goal && move_cost(&way, rooms, others, (last, to), true).is_some();
    if reached {
        spots.push(to);
    }
    spots.dedup();
    let spots = straighten_among(&way, rooms, others, &spots, &allowed);
    let cost: u64 = spots
        .windows(2)
        .map(|pair| move_cost(&way, rooms, others, (pair[0], pair[1]), true).unwrap_or(0))
        .sum();
    SizedPath {
        spots,
        cost: cost / FINE,
        reached,
    }
}

/// The cells a route from `from` starts at, with what getting to each takes:
/// its own cell, if its middle has room; else, out of their depth, the side
/// all round (`way_ashore`); else (beside a tree's trunk inside its cell,
/// say) each neighbour with room that a straight walk from `from` reaches, so
/// a journey asked again there carries on. None: boxed in.
fn starts(
    way: &LevelWay,
    rooms: &RoomMap,
    others: &[Other],
    from: Spot,
    allowed: &impl Fn(i64, i64) -> bool,
) -> Vec<((i64, i64), u64)> {
    let start = from.cell();
    if rooms.has_room(start.0, start.1) {
        return vec![(start, 0)];
    }
    let straight_to = |cell: (i64, i64)| {
        if !rooms.has_room(cell.0, cell.1) || !allowed(cell.0, cell.1) {
            return None;
        }
        let cost = move_cost(way, rooms, others, (from, Spot::middle_of(cell)), false)?;
        Some((cell, cost))
    };
    let ashore = way_ashore(way.level, start, straight_to);
    if !ashore.is_empty() {
        return ashore;
    }
    DIRECTIONS
        .into_iter()
        .map(|(dx, dy)| (start.0 + dx, start.1 + dy))
        .filter_map(straight_to)
        .collect()
}

/// Whether a cell is one a jump can go over (water isn't, for a swimmer).
fn jumpable(level: &Level, footing: Footing, (x, y): (i64, i64)) -> bool {
    let cell = level.cell(x, y);
    cell == Cell::Fence || (cell.is_jumpable() && !has_footing_by(level, footing, x, y))
}
