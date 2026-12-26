//! Routes on a level or in the Hall for the player's journeys: at any angle,
//! for their size, round steep slopes and (for a good swimmer) across water
//! (`shared::pathfinding::find_sized_path_among`), going round people who
//! aren't enemies where it reasonably can (`route_help::people`).

use std::collections::HashSet;

use shared::clearance::{Other, RoomMap};
use shared::creature::Size;
use shared::dungeon::Level;
use shared::movement::{Gait, LevelWay};
use shared::pathfinding::{SizedPath, find_sized_path_among};
use shared::relief::Relief;
use shared::spot::Spot;

/// The quickest route from `from` to the middle of cell `goal` through the
/// cells `known` accepts, on the level's ground (`relief`) for a player of
/// `size` with this `gait`: through closed doors as if open (they are opened
/// on the way), and through one known to be locked only if there is no other
/// way; round `people` where it reasonably can, else squeezing past them; and
/// never through a lit fire (`burning`), unless it is the goal.
pub(super) fn level_route(
    level: &Level,
    (relief, gait): (Option<&Relief>, Gait),
    (from, size): (Spot, Size),
    goal: (i64, i64),
    (people, burning): (&[Other], &HashSet<(i64, i64)>),
    known: impl Fn(i64, i64) -> bool + Copy,
) -> SizedPath {
    let known = |x, y| known(x, y) && ((x, y) == goal || !burning.contains(&(x, y)));
    let open = level.with_all_doors_open();
    let rooms = RoomMap::new_by(&open, size, gait.footing());
    let way = LevelWay {
        level: &open,
        relief,
        terrain: None,
        gait,
    };
    let to = Spot::middle_of(goal);
    let unlocked = |x, y| known(x, y) && !level.is_locked(x, y);
    let path = find_sized_path_among(&way, &rooms, (from, to), people, None, unlocked);
    if path.reached {
        return path;
    }
    let tried = find_sized_path_among(&way, &rooms, (from, to), people, None, known);
    if tried.reached { tried } else { path }
}
