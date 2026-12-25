//! Straightening a route of cells' middles to any angle.

use super::sized_path::move_cost;
use crate::clearance::{Other, RoomMap};
use crate::movement::{LevelWay, PIECE};
use crate::spot::{FINE, Spot};

/// The same route with corners cut: from each spot, straight on to the
/// furthest later one that a single legal walk (no jump) reaches for no more
/// than going through the spots between, priced along `way` for `rooms`'s
/// size, so squeezes and slopes are never made worse. Jumps stay as they are.
/// The first and last spots are kept. Costs are compared to the nearest unit
/// up, as each piece of a leg rounds by itself.
pub fn straighten_spots(way: &LevelWay, rooms: &RoomMap, spots: &[Spot]) -> Vec<Spot> {
    straighten_among(way, rooms, &[], spots, &|_, _| true)
}

/// `straighten_spots` with `others` in the way, priced as the search prices
/// them (`sized_path::move_cost`), so a corner cut never goes through someone
/// the route went round, nor through a cell `allowed` refuses.
pub(super) fn straighten_among(
    way: &LevelWay,
    rooms: &RoomMap,
    others: &[Other],
    spots: &[Spot],
    allowed: &impl Fn(i64, i64) -> bool,
) -> Vec<Spot> {
    let Some(&first) = spots.first() else {
        return Vec::new();
    };
    let cost = |a: Spot, b: Spot| move_cost(way, rooms, others, (a, b), true).unwrap_or(u64::MAX);
    let mut out = vec![first];
    let mut i = 0;
    while i + 1 < spots.len() {
        let mut j = i + 1;
        // What going through the spots costs, from `i` to `j + 1`.
        let mut through = cost(spots[i], spots[j]);
        while j + 1 < spots.len() {
            through = through.saturating_add(cost(spots[j], spots[j + 1]));
            match move_cost(way, rooms, others, (spots[i], spots[j + 1]), false) {
                Some(direct)
                    if direct <= through.div_ceil(FINE).saturating_mul(FINE)
                        && keeps_to(spots[i], spots[j + 1], allowed) =>
                {
                    j += 1;
                }
                _ => break,
            }
        }
        out.push(spots[j]);
        i = j;
    }
    out
}

/// Whether a straight walk from `a` to `b` stays in cells `allowed` accepts
/// (the one it starts in aside), looked at every quarter `PIECE`.
fn keeps_to(a: Spot, b: Spot, allowed: &impl Fn(i64, i64) -> bool) -> bool {
    let count = (a.distance(b) * 4).div_ceil(PIECE).max(1) as i64;
    let mut last = a.cell();
    (1..=count).all(|i| {
        let cell = a.towards(b, i, count).cell();
        let fresh = cell != last;
        last = cell;
        !fresh || cell == a.cell() || allowed(cell.0, cell.1)
    })
}
