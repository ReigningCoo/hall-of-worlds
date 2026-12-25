//! Dropping a ruin's floors that nobody can walk to.
//!
//! Damage may leave a floor in pieces, each with its own stairs, so a floor
//! whose own stairs still meet may be one you can only arrive on in the wrong
//! piece. This follows every way through all the floors together.

use super::super::grid::Reach;
use super::super::{SiteLevel, StairsDirection};
use super::end_at_the_top;

/// Drops the floors above the first with no stairs up that can be walked to
/// from the way in, up and down any of the stairs on the way.
pub(super) fn drop_unreached(floors: &mut Vec<SiteLevel>) {
    let Some(entrance) = floors.first().and_then(|ground| ground.entrance) else {
        return;
    };
    let reached = reach_all(floors, entrance);
    let ends = (floors.iter().zip(&reached)).position(|(floor, reach)| {
        !(floor.stairs.iter()).any(|s| s.direction == StairsDirection::Up && reach.is(s.x, s.y))
    });
    if let Some(top) = ends.filter(|&top| top + 1 < floors.len()) {
        floors.truncate(top + 1);
        end_at_the_top(floors);
    }
}

/// What can be walked to on each floor from the ground floor's `entrance`. A
/// staircase is on the same cell of both its floors.
fn reach_all(floors: &[SiteLevel], entrance: (i64, i64)) -> Vec<Reach> {
    let mut reached: Vec<Reach> = (floors.iter())
        .map(|floor| Reach::new(&floor.level))
        .collect();
    let mut arrivals = vec![(0, entrance)];
    while let Some((index, at)) = arrivals.pop() {
        if reached[index].is(at.0, at.1) {
            continue;
        }
        reached[index].spread(&floors[index].level, &[at]);
        for stairs in &floors[index].stairs {
            let to = match stairs.direction {
                StairsDirection::Up => Some(index + 1),
                // (The ground floor's lead to a basement, never ruined.)
                StairsDirection::Down => index.checked_sub(1),
            };
            let there = (stairs.x, stairs.y);
            if let Some(to) = to.filter(|&to| to < floors.len())
                && reached[index].is(there.0, there.1)
                && !reached[to].is(there.0, there.1)
                && floors[to].level.is_walkable(there.0, there.1)
            {
                arrivals.push((to, there));
            }
        }
    }
    reached
}

#[cfg(test)]
mod tests;
