//! A site's level as quests put things on it (a boss brought back, a "Slay"
//! step's extras, someone waiting to be seen home): the player's own level in
//! a site, or the first level of a site set into the wilderness, whose
//! cutout they stand in. What a quest puts there is worked out on the site's
//! own cells, so it is in the same place either way.

use shared::dungeon::Level;
use shared::poi::Poi;
use shared::spot::{CELL_SPAN, Spot};

use super::{Mirror, Visit};
use crate::ServerWorld;
use crate::storage::SiteId;

/// See the module.
pub(crate) struct QuestGround {
    pub(crate) poi: Poi,
    /// The population there, whose mobs are about: the site's level's, or the
    /// wilderness's area's.
    pub(crate) place: (SiteId, u32),
    /// The site and level it is, and how many the site has.
    pub(crate) home: (SiteId, u32),
    pub(crate) levels: u32,
    /// The site's own level, and its stairs.
    pub(crate) level: Level,
    pub(crate) stairs: Vec<(i64, i64)>,
    /// Added to one of its cells, gives the player's level's.
    pub(crate) shift: (i64, i64),
}

impl QuestGround {
    /// For a mob put here (`Mob::kept_in`): its site, when it is about in the
    /// wilderness.
    pub(crate) fn kept_in(&self) -> Option<SiteId> {
        (self.place.0 != self.home.0).then_some(self.home.0)
    }

    /// Where one of the site's cells is on the player's level.
    pub(crate) fn here(&self, (x, y): (i64, i64)) -> (i64, i64) {
        (x + self.shift.0, y + self.shift.1)
    }
}

impl Visit {
    /// The site's level the player is on for quests, if any.
    pub(crate) fn quest_ground(&self, world: &mut ServerWorld) -> Option<QuestGround> {
        let place = self.population();
        if let (Some(poi), Some(site)) = (self.poi(), self.site()) {
            let population = world.populations.0.get(&place);
            return Some(QuestGround {
                poi: *poi,
                place,
                home: place,
                levels: site.levels(),
                level: population.map_or_else(|| self.cells().clone(), |p| p.level().clone()),
                stairs: world.stairs_of(place),
                shift: (0, 0),
            });
        }
        let poi = self.quest_place()?.poi;
        let mirror = *self.set_in(SiteId::Poi(poi.chunk))?;
        let site = super::wild::site_as_saved(world, &poi)?;
        let first = site.level(mirror.index);
        Some(QuestGround {
            poi,
            place,
            home: (mirror.id, mirror.index),
            levels: site.levels(),
            stairs: first.stairs.iter().map(|s| (s.x, s.y)).collect(),
            level: first.level,
            shift: (-mirror.offset.0, -mirror.offset.1),
        })
    }

    /// The site `id` set into the wilderness round the player, if it is.
    pub(super) fn set_in(&self, id: SiteId) -> Option<&Mirror> {
        self.mirrors.iter().find(|mirror| mirror.id == id)
    }

    /// Where `spot` of level `index` of site `id` is on the player's level:
    /// itself on that level, or in the site's cutout in the wilderness.
    /// `None` if that level isn't here.
    pub(crate) fn spot_here(&self, (id, index): (SiteId, u32), spot: Spot) -> Option<Spot> {
        if !self.is_wilderness() && (id, index) == (self.id, self.index) {
            return Some(spot);
        }
        let mirror = self.set_in(id).filter(|mirror| mirror.index == index)?;
        Some(moved(spot, (-mirror.offset.0, -mirror.offset.1)))
    }

    /// The other way: the site's level and spot of one on the player's
    /// level, a site's cutout in the wilderness counting as the site's.
    pub(crate) fn site_spot(&self, spot: Spot) -> ((SiteId, u32), Spot) {
        let (x, y) = spot.cell();
        let covering = self.mirrors.iter().find(|m| m.of(x, y).is_some());
        match covering {
            Some(mirror) => ((mirror.id, mirror.index), moved(spot, mirror.offset)),
            None => (self.population(), spot),
        }
    }
}

/// A spot this many cells along.
fn moved(spot: Spot, (dx, dy): (i64, i64)) -> Spot {
    spot.offset(dx * CELL_SPAN, dy * CELL_SPAN)
}
