//! Where a place's own cells are on the levels mobs walk: a site's first
//! level set into the wilderness is part of every live area holding it, so
//! what happens at one of its cells (a door opened, an alarm, a net) is for
//! those areas' mobs too.

use super::place;
use crate::ServerWorld;
use crate::sites::{PlantKey, cell_of, plant_key};
use crate::storage::SiteId;

/// A population: a site's level's, or a live area's.
type Place = (SiteId, u32);

impl ServerWorld {
    /// Every population with the cell `key` is kept at on its level, and that
    /// cell there.
    pub(crate) fn on_levels(&self, key: PlantKey) -> Vec<(Place, (i64, i64))> {
        let (site, index, at) = key;
        let width = self.wilderness.wild.width();
        let own = (site != SiteId::Wilderness && self.populations.0.contains_key(&(site, index)))
            .then_some(((site, index), at));
        let areas = self.wilderness.areas.areas.iter().filter_map(|(&n, area)| {
            let bounds = self.populations.0.get(&place(n))?.level.bounds();
            let wild = (SiteId::Wilderness, 0);
            let cell = cell_of(key, wild, Some(width), &area.mirrors, bounds)?;
            Some((place(n), cell))
        });
        own.into_iter().chain(areas).collect()
    }

    /// Every population that may have mobs on level `index` of `site`: its
    /// own, and those of the live areas it is set into (all of them, for the
    /// wilderness itself).
    pub(crate) fn populations_on(&self, site: SiteId, index: u32) -> Vec<Place> {
        let own = (site, index);
        let own =
            (site != SiteId::Wilderness && self.populations.0.contains_key(&own)).then_some(own);
        let areas = self.wilderness.areas.areas.iter().filter(|(_, area)| {
            site == SiteId::Wilderness
                || (area.mirrors.iter()).any(|mirror| (mirror.id, mirror.index) == (site, index))
        });
        own.into_iter()
            .chain(areas.map(|(&n, _)| place(n)))
            .collect()
    }

    /// Whose cell `(x, y)` of a population's level is, and which: the other
    /// way from `on_levels`, but the wilderness's own as they are, not round
    /// the planet (as its traps are kept).
    pub(crate) fn kept_at(&self, population: Place, (x, y): (i64, i64)) -> PlantKey {
        let (site, index) = population;
        let area = (site == SiteId::Wilderness)
            .then(|| self.wilderness.areas.areas.get(&index))
            .flatten();
        let Some(area) = area else {
            return (site, index, (x, y));
        };
        plant_key(site, 0, &area.mirrors, x, x, y)
    }
}
