//! Where someone who has come no further than a level starts on it: a key must
//! be found from there, never only by coming back from beyond the door it is
//! for by other stairs.

use shared::mob::Floor;
use shared::site::{Exit, SiteLevel};

/// The cells anyone first comes onto level `floor` by: from outside on the
/// first level, else every staircase from the level before it (a basement's is
/// the ground floor). All of the level's stairs if none leads back.
pub(in crate::sites) fn ways_in(floor: Floor, level: &SiteLevel) -> Vec<(i64, i64)> {
    if floor.index == 0 {
        return vec![level.arrive(Exit::WorldMap)];
    }
    let before = match floor.basement {
        true => 0,
        false => floor.index - 1,
    };
    let by = |back: bool| {
        let stairs = level.stairs.iter();
        let stairs = stairs.filter(|s| !back || s.to == Exit::Level(before));
        stairs.map(|s| (s.x, s.y)).collect::<Vec<_>>()
    };
    let back = by(true);
    match back.is_empty() {
        true => by(false),
        false => back,
    }
}

#[cfg(test)]
mod tests;
