//! Spurs to clue pois: the largest pois that stay hidden until found
//! (pyramids, towers, castles, forts) each get one road to their nearest town,
//! so a road leads everyone towards them. They never join the towns' network,
//! so towns' own roads and layouts (`town_sides`) don't change.

use super::network::{crosses, distance_squared};
use super::{MARGIN, RANGE, RoadKind, RoadLink};
use crate::poi::{Poi, PoiMap};

/// Every clue poi's spur that may pass through `min..=max`, with its kind.
pub(super) fn spurs_in_area(
    pois: &PoiMap,
    min: (i64, i64),
    max: (i64, i64),
) -> Vec<(RoadLink, RoadKind)> {
    // A spur stays within `MARGIN` of the box its two ends make, and its town
    // is within `RANGE` of the clue poi.
    let reach = RANGE + MARGIN;
    let near = pois.in_area(
        (min.0 - reach - RANGE, min.1 - reach - RANGE),
        (max.0 + reach + RANGE, max.1 + reach + RANGE),
    );
    let towns: Vec<&Poi> = near.iter().filter(|poi| poi.kind.is_town()).collect();
    let mut spurs = Vec::new();
    for clue in near
        .iter()
        .filter(|poi| RoadKind::of_clue(poi.kind).is_some())
    {
        let Some(town) = nearest_town(clue, &towns) else {
            continue;
        };
        if !crosses(clue, town, min, max) {
            continue;
        }
        if let Some(kind) = RoadKind::spur(clue.kind, town.kind) {
            spurs.push((RoadLink::new(clue.chunk, town.chunk), kind));
        }
    }
    spurs
}

/// The town nearest a clue poi within `RANGE`, ties going to the smaller
/// chunk. `towns` must hold every town within `RANGE` of it.
fn nearest_town<'a>(clue: &Poi, towns: &[&'a Poi]) -> Option<&'a Poi> {
    towns
        .iter()
        .copied()
        .filter(|town| distance_squared(clue, town) <= RANGE * RANGE)
        .min_by_key(|town| (distance_squared(clue, town), town.chunk))
}
