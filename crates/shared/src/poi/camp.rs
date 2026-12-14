//! Bandit camps (Bestiary plan PR 4, owner's design 2026-12-13): rare, in
//! chunks near the roads between towns but away from the towns themselves.
//! Roads only join towns within `road::RANGE` chunks of each other, so a
//! chunk a few chunks from a town lies near the roads leaving it; the camp
//! never needs the roads worked out (only the server does that).

use super::{ChunkPos, Poi, PoiKind, PoiMap};

/// Of each 1000 chunks with a poi that could be a camp (Claude's first
/// guess), how many are, by a hash of their own, if a town is at the right
/// distance.
pub const CAMPS_PER_THOUSAND: u64 = 25;

/// How far a camp's chunk is from the nearest town's, in chunks each way:
/// at least the first, so no town is next door, and a town within the
/// second, so the roads out of it pass near.
pub const CAMP_TOWN_DISTANCE: (i64, i64) = (2, 4);

impl PoiMap {
    /// `poi` as a bandit camp, if its chunk rolls one and the towns round it
    /// suit; else as it was. Towns, oases, farms and herbalists' huts stay.
    pub(super) fn camped(&self, poi: Poi) -> Poi {
        let rolled = PoiKind::ALL[..PoiKind::ROLLED as usize].contains(&poi.kind);
        if !rolled || self.roll("bandit camps", poi.chunk) >= CAMPS_PER_THOUSAND {
            return poi;
        }
        if !self.camp_fits(poi.chunk) {
            return poi;
        }
        Poi {
            kind: PoiKind::BanditCamp,
            ..poi
        }
    }

    /// Whether a camp may stand in `chunk`: no town nearer than
    /// `CAMP_TOWN_DISTANCE.0` chunks, and one within `.1`.
    fn camp_fits(&self, chunk: ChunkPos) -> bool {
        let (near, far) = CAMP_TOWN_DISTANCE;
        let mut nearest = i64::MAX;
        for dy in -far..=far {
            for dx in -far..=far {
                let at = ChunkPos {
                    x: chunk.x + dx,
                    y: chunk.y + dy,
                };
                if self.placed(at).is_some_and(|poi| poi.kind.is_town()) {
                    nearest = nearest.min(dx.abs().max(dy.abs()));
                }
            }
        }
        (near..=far).contains(&nearest)
    }
}

#[cfg(test)]
#[path = "camp_tests.rs"]
mod tests;
