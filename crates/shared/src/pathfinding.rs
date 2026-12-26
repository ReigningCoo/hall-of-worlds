//! Finding a way across one level: the quickest route of legal steps from one
//! point to another (A*), for the player, monsters and spells. See
//! `docs/context/shared/pathfinding.md`.
//!
//! Every move comes from `movement::step_on_level` and is priced by
//! `movement::step_cost`, so a path is one the server would accept and its
//! cost is the time it takes to walk.

// Split into files (`cargo xtask lint` keeps files small).
mod distance_map;
mod find_path;
mod flood;
mod measure;
mod path;
mod sized_path;
mod straighten;
mod straighten_spots;
mod way_ashore;
mod world_path;

pub use distance_map::DistanceMap;
pub use find_path::{find_path, find_path_by};
pub use flood::Flood;
use measure::{distance_squared, least_cost};
pub use path::Path;
pub use sized_path::{PAST_SOMEONE, SizedPath, find_sized_path, find_sized_path_among};
pub use straighten::{straighten, straighten_by};
pub use straighten_spots::straighten_spots;
pub use world_path::{WORLD_ROUTE_REACH, find_world_path};

/// The order steps are tried in, so equally quick routes always come out the
/// same.
const DIRECTIONS: [(i64, i64); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
];

#[cfg(test)]
mod avoid_tests;
#[cfg(test)]
mod crowd_tests;
#[cfg(test)]
mod furniture_tests;
#[cfg(test)]
mod road_tests;
#[cfg(test)]
mod sized_tests;
#[cfg(test)]
mod slope_tests;
#[cfg(test)]
mod tests;
