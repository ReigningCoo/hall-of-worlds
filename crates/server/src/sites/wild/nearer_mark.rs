//! A map mark of the player's own nearer their point than the poi they would
//! go into: exploring arrives there instead (a bag left near a pyramid).

use shared::map_mark::MapMark;
use shared::wilderness::Wilderness;

/// The player's mark nearest `from` (in wilderness cells), if it is strictly
/// nearer than `poi` (the middle of the poi's point, in cells): measured the
/// near way round the planet. On a tie the poi wins.
pub(super) fn nearer_mark(
    marks: &[MapMark],
    wild: &Wilderness,
    from: (i64, i64),
    poi: (i64, i64),
) -> Option<(i64, i64)> {
    let width = wild.width();
    let apart = |(x, y): (i64, i64)| {
        let dx = (x - from.0).rem_euclid(width);
        let dx = dx.min(width - dx);
        let dy = y - from.1;
        dx * dx + dy * dy
    };
    let to_poi = apart(poi);
    marks
        .iter()
        .map(|mark| (apart(mark.at), mark.at))
        .filter(|&(apart, _)| apart < to_poi)
        .min()
        .map(|(_, at)| at)
}
