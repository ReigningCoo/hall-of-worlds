//! How near a poi a player must stand on the world map to go into it (by
//! Down, or a click on it), or to find a hidden one: the same rules on both
//! sides.

use super::Poi;

/// How far apart, in world map points, the middles of the player's token and
/// a poi's may be for the player to go into it: both are 16 points across,
/// and at 11 apart about a fifth of their area overlaps (owner).
pub const ENTER_DISTANCE: i64 = 11;

/// How far apart, in world map points, the middles of the player's token and
/// a hidden poi's may be for the player to find it by walking past: half
/// their width, so the two tokens overlap by half (owner, 2026-12-09).
/// Searching reaches further (hidden pois plan, PR 3).
pub const FIND_DISTANCE: i64 = 8;

/// Whether a player at `(x, y)` on the world map may go into `poi`: within
/// `ENTER_DISTANCE` of its middle.
pub fn can_enter_from(poi: &Poi, at: (i64, i64), width: i64) -> bool {
    within(poi, at, ENTER_DISTANCE, width)
}

/// Whether `(x, y)` on the world map is within `distance` points of `poi`'s
/// middle: a straight line, the near way round a planet `width` points round.
pub fn within(poi: &Poi, at: (i64, i64), distance: i64, width: i64) -> bool {
    within_squared(poi, at, distance * distance, width)
}

/// Whether `(x, y)` is within the distance whose square is `squared` of
/// `poi`'s middle, as `within` (Search's reach, `search::SEARCH_REACH_SQUARED`,
/// is no whole number of points).
pub fn within_squared(poi: &Poi, (x, y): (i64, i64), squared: i64, width: i64) -> bool {
    let dx = (poi.x - x).rem_euclid(width);
    let dx = dx.min(width - dx);
    let dy = poi.y - y;
    dx * dx + dy * dy <= squared
}

#[cfg(test)]
mod tests;
